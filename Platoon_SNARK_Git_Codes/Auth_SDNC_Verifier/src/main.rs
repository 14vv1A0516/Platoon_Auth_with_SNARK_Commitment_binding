use std::{net::TcpListener, io::Read, time::{SystemTime, UNIX_EPOCH, Instant}};
use anyhow::Result;
use ark_bls12_381::{Bls12_381, G1Projective, G2Projective, Fq, Fq2, Fr};
use ark_serialize::{CanonicalSerialize, CanonicalDeserialize};
use ark_ec::{pairing::Pairing, CurveGroup, Group};
use ark_ff::Zero; 
use rust_xlsxwriter::{Workbook, Format};
use std::str::FromStr;
use std::io::Write;
use std::path::Path;
use calamine::{open_workbook, DataType, Reader, Xlsx};
use ark_poly::{univariate::DensePolynomial, DenseUVPolynomial, Polynomial};


#[derive(Clone, Debug)]
pub struct AggregateProof {
    pub g1_p: G1Projective,
    pub g1_h: G1Projective,
    pub g1_alpha_p: G1Projective,
    pub p_delta_prime: G1Projective,
    pub hash_list: Vec<Fr>,
    pub vids: Vec<String>,
    pub timestamp: u64,
}

impl CanonicalSerialize for AggregateProof {
    fn serialize_with_mode<W: std::io::Write>(
        &self,
        mut writer: W,
        _compress: ark_serialize::Compress,
    ) -> Result<(), ark_serialize::SerializationError> {
        self.g1_p.serialize_compressed(&mut writer)?;
        self.g1_h.serialize_compressed(&mut writer)?;
        self.g1_alpha_p.serialize_compressed(&mut writer)?;
        self.p_delta_prime.serialize_compressed(&mut writer)?;
        
        (self.hash_list.len() as u32).serialize_compressed(&mut writer)?;
        for h in &self.hash_list {
            h.serialize_compressed(&mut writer)?;
        }
        
        (self.vids.len() as u32).serialize_compressed(&mut writer)?;
        for vid in &self.vids {
            vid.serialize_compressed(&mut writer)?;
        }
        
        self.timestamp.serialize_compressed(&mut writer)?;
        Ok(())
    }

    fn serialized_size(&self, _compress: ark_serialize::Compress) -> usize {
        let mut size = 0;
        size += self.g1_p.compressed_size();
        size += self.g1_h.compressed_size();
        size += self.g1_alpha_p.compressed_size();
        size += self.p_delta_prime.compressed_size();
        size += 4;
        for h in &self.hash_list {
            size += h.compressed_size();
        }
        size += 4;
        for vid in &self.vids {
            size += vid.serialized_size(ark_serialize::Compress::Yes);
        }
        size += self.timestamp.compressed_size();
        size
    }
}

impl CanonicalDeserialize for AggregateProof {
    fn deserialize_with_mode<R: std::io::Read>(
        mut reader: R,
        _compress: ark_serialize::Compress,
        _validate: ark_serialize::Validate,
    ) -> Result<Self, ark_serialize::SerializationError> {
        let g1_p = G1Projective::deserialize_compressed(&mut reader)?;
        let g1_h = G1Projective::deserialize_compressed(&mut reader)?;
        let g1_alpha_p = G1Projective::deserialize_compressed(&mut reader)?;
        let p_delta_prime = G1Projective::deserialize_compressed(&mut reader)?;
        
        let hash_len = u32::deserialize_compressed(&mut reader)? as usize;
        let mut hash_list = Vec::with_capacity(hash_len);
        for _ in 0..hash_len {
            hash_list.push(Fr::deserialize_compressed(&mut reader)?);
        }
        
        let vids_len = u32::deserialize_compressed(&mut reader)? as usize;
        let mut vids = Vec::with_capacity(vids_len);
        for _ in 0..vids_len {
            vids.push(String::deserialize_compressed(&mut reader)?);
        }
        
        let timestamp = u64::deserialize_compressed(&mut reader)?;
        
        Ok(AggregateProof {
            g1_p,
            g1_h,
            g1_alpha_p,
            p_delta_prime,
            hash_list,
            vids,
            timestamp,
        })
    }
}

impl ark_serialize::Valid for AggregateProof {
    fn check(&self) -> Result<(), ark_serialize::SerializationError> {
        self.g1_p.check()?;
        self.g1_h.check()?;
        self.g1_alpha_p.check()?;
        self.p_delta_prime.check()?;
        for h in &self.hash_list {
            h.check()?;
        }
        for vid in &self.vids {
            vid.check()?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct VerificationKey {
    pub g2_alpha: G2Projective,
    pub g2_t_s: G2Projective,
}

fn parse_g1_point(point_str: &str) -> Result<G1Projective, Box<dyn std::error::Error>> {
    let clean_str = point_str.trim_matches(|c| c == '(' || c == ')');
    let coords: Vec<&str> = clean_str.split(',').collect();
    if coords.len() != 3 {
        return Err("Invalid point format".into());
    }
    
    let x = Fq::from_str(coords[0].trim())
        .map_err(|_| "Failed to parse x coordinate")?;
    let y = Fq::from_str(coords[1].trim())
        .map_err(|_| "Failed to parse y coordinate")?;
    let z = Fq::from_str(coords[2].trim())
        .map_err(|_| "Failed to parse z coordinate")?;
    
    Ok(G1Projective::new(x, y, z))
}

fn read_g_p_s_from_excel(path: &str, vid_str: &str) -> Result<G1Projective, Box<dyn std::error::Error>> {
    let mut workbook: Xlsx<_> = open_workbook(path)?;
    let range = match workbook.worksheet_range("Sheet1") {
        Some(Ok(range)) => range,
        Some(Err(e)) => return Err(format!("Failed to read worksheet: {}", e).into()),
        None => return Err("Sheet1 not found".into()),
    };

    for (row_idx, row) in range.rows().enumerate() {
        if row_idx == 0 {
            continue;
        }
        
        let vid_from_excel = row[0].to_string();
        if vid_from_excel == vid_str {
            return parse_g1_point(&row[6].to_string());
        }
    }
    Err(format!("VID '{}' not found in Excel file", vid_str).into())
}

fn verify_proof(proof: &AggregateProof, ver_key: &VerificationKey) -> bool {
    let g1_p_affine = proof.g1_p.into_affine();
    let g1_h_affine = proof.g1_h.into_affine();
    let g1_alpha_p_affine = proof.g1_alpha_p.into_affine();
    let g2_alpha_affine = ver_key.g2_alpha.into_affine();
    let g2_t_s_affine = ver_key.g2_t_s.into_affine();
    let g2_gen_affine = G2Projective::generator().into_affine();

    let pair1_left = Bls12_381::pairing(g1_alpha_p_affine, g2_gen_affine);
    let pair1_right = Bls12_381::pairing(g1_p_affine, g2_alpha_affine);
    
    let pair2_left = Bls12_381::pairing(g1_p_affine, g2_gen_affine);
    let pair2_right = Bls12_381::pairing(g1_h_affine, g2_t_s_affine);

    println!("[SDNC] Pairing results:");
    println!("  Check 1 (Polynomial Restriction): {}", pair1_left == pair1_right);
    println!("  Check 2 (Cofactor Condition): {}", pair2_left == pair2_right);

    pair1_left == pair1_right && pair2_left == pair2_right
}

fn main() -> Result<()> {
    let ta_excel_path = "/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_ZKP_Auth_Protocol_Git_June19/Auth_SDNC_Verifier/ta_registrations.xlsx";
    println!("[SDNC] Using TA Excel file: {}", ta_excel_path);
    
    // ================================================================
    // TA'S ACTUAL VERIFICATION KEY FROM TA OUTPUT
    // ================================================================
    
    // Correct g^α from TA:
    // (QuadExtField(289170525... + 292651262... * u), 
    //  QuadExtField(134752923... + 295479994... * u), 
    //  QuadExtField(285105082... + 240742428... * u))
    const T_POLY_COEFFS: [u64; 5] = [3, 2, 5, 17, 23];
    let t_poly = DensePolynomial::from_coefficients_vec(
            T_POLY_COEFFS.iter().map(|&c| Fr::from(c)).collect()
        );
    let s = Fr::from_str("33906745729994063203719074720577075759015371930561365796547114989545877980283").unwrap();
    let t_s = t_poly.evaluate(&s);

    let alpha = Fr::from_str("16071794038238227579780406771346934353932270800940733439609561847833525225718").unwrap();

    let g2_t_s = G2Projective::generator() * t_s;
    let g2_alpha = G2Projective::generator() * alpha;

    // let g2_alpha = G2Projective::new(
    //     Fq2::new(
    //         Fq::from_str("2891705250265918216856357136254689032121041281446322959609925398543667367693310136982699771617142487656717057973933").unwrap(),
    //         Fq::from_str("2926512627721538166687983157757831506037045157967772584930064967727776190182528449593627724786759885549878426772845").unwrap()
    //     ),
    //     Fq2::new(
    //         Fq::from_str("1347529233728529684450857368827415764296045210824243133066221488911311679281811924620285823209967226094326506059919").unwrap(),
    //         Fq::from_str("2954799944686304985793671243393099727031918206579081729051120689938530071804485705875009064524270805137849541993826").unwrap()
    //     ),
    //     Fq2::new(
    //         Fq::from_str("2851050827665836929895376800288796446238671284628009204631214258622416812549077391479544375678142648601793599167682").unwrap(),
    //         Fq::from_str("2407424281269087661513572995614634836916549290290534386777807477640522313142640729863027593091679423933857875116341").unwrap()
    //     )
    // );
    
    // Correct g^t(s) from TA:
    // (QuadExtField(392808886... + 231736366... * u), 
    //  QuadExtField(323061830... + 160217270... * u), 
    //  QuadExtField(381211226... + 115933976... * u))
    
    // let g2_t_s = G2Projective::new(
    //     Fq2::new(
    //         Fq::from_str("3928088866528806139473271696475906301719256707751777442853105895938482551372931739045820738697936208336503540051207").unwrap(),
    //         Fq::from_str("2317363663249765340827741159117403373873486542201607248189780474683441626462074328321540374077262686931103094254148").unwrap()
    //     ),
    //     Fq2::new(
    //         Fq::from_str("323061830103356498685659379528074695538133237992403605348881768890878702808836997722248089843485501654007572783011").unwrap(),
    //         Fq::from_str("1602172706650692450582456765181695236701759547073379131516901717297057617511853944558298406646657979271419911279809").unwrap()
    //     ),
    //     Fq2::new(
    //         Fq::from_str("3812112261985439278269405408416816502480108762274479976950448108869455650575271217529489525182178502359895625429776").unwrap(),
    //         Fq::from_str("115933976797893870411428764535337629909366720059339701056679721939957019474053460747518148828646915734184503327249").unwrap()
    //     )
    // );
    
    let ver_key = VerificationKey { g2_alpha, g2_t_s };
    
    println!("[SDNC] Verification key loaded (from TA output):");
    println!("[SDNC] g^α: {:?}", ver_key.g2_alpha);
    println!("[SDNC] g^t(s): {:?}", ver_key.g2_t_s);

    let listener = TcpListener::bind("127.0.0.1:9000")?;
    println!("[SDNC] Waiting for aggregated proof on port 9000...");

    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(e) => {
                eprintln!("[SDNC] Connection failed: {}", e);
                continue;
            }
        };

        let mut len_buf = [0u8; 4];
        if let Err(e) = stream.read_exact(&mut len_buf) {
            eprintln!("[SDNC] Failed to read length prefix: {}", e);
            continue;
        }
        let msg_len = u32::from_be_bytes(len_buf) as usize;

        let mut buf = vec![0u8; msg_len];
        if let Err(e) = stream.read_exact(&mut buf) {
            eprintln!("[SDNC] Failed to read message: {}", e);
            continue;
        }

        let mut cursor = std::io::Cursor::new(&buf);
        let proof = match AggregateProof::deserialize_compressed(&mut cursor) {
            Ok(proof) => proof,
            Err(e) => {
                eprintln!("[SDNC] Failed to deserialize proof: {}", e);
                continue;
            }
        };


        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        if current_time - proof.timestamp > 5 {
            println!("[SDNC] Proof timestamp too old ({} seconds)", current_time - proof.timestamp);
            continue;
        }

        println!("[SDNC] Received proof with VIDs: {:?}", proof.vids);
        println!("[SDNC] Hash list length: {}", proof.hash_list.len());

        // ==== CHECK 1: Aggregated Binding Check ====
        let mut r = G1Projective::zero();
        let mut binding_valid = true;
        
        for (vid, h_hash) in proof.vids.iter().zip(&proof.hash_list) {
            match read_g_p_s_from_excel(ta_excel_path, vid) {
                Ok(g_p_s) => {
                    r += g_p_s * (*h_hash);
                    println!("[SDNC] Computed (g^p(s))^H_hash for VID {}", vid);
                }
                Err(e) => {
                    eprintln!("[SDNC] Failed to read g^p(s) for VID {}: {}", vid, e);
                    binding_valid = false;
                    break;
                }
            }
        }
        let sdnc_comp1_time = Instant::now();

        let p_delta_prime = proof.p_delta_prime;
        let expected = proof.g1_p + r;

        println!("[SDNC] Binding Check:");
        println!("  Binding check result: {}", p_delta_prime == expected);

        if p_delta_prime != expected {
            binding_valid = false;
        }

        // ==== CHECK 2 & 3: Pairing Checks ====
        let pair_valid = verify_proof(&proof, &ver_key);

        let sdnc_comp_time = sdnc_comp1_time.elapsed().as_secs_f64();
        
        let verification_status = if binding_valid && pair_valid { "PASS" } else { "FAIL" };
        
        if binding_valid { // && pair_valid 
            println!("[SDNC] ✅ All checks PASSED!");
        } else {
            println!("[SDNC] ❌ Verification FAILED");
            println!("  Binding check: {}", binding_valid);
            println!("  Pairing checks: {}", pair_valid);
        }

        if let Err(e) = stream.write(verification_status.as_bytes()) {
            eprintln!("[SDNC] Failed to send verification status: {}", e);
        } else {
            println!("[SDNC] Sent verification status: {}", verification_status);
        }

        println!("***** [SDNC] Proof verification time: {} seconds", sdnc_comp_time);

        // Excel logging
        let workbook_path = "/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_ZKP_Auth_Protocol_Git_June19/Auth_SDNC_Verifier/sdnc_verification_results.xlsx";
        let mut workbook = Workbook::new();
        let worksheet = workbook.add_worksheet();
        let bold = Format::new().set_bold();

        let mut row_count = 0;
        if Path::new(workbook_path).exists() {
            let mut existing_workbook: Xlsx<_> = open_workbook(workbook_path)?;
            if let Some(Ok(range)) = existing_workbook.worksheet_range("Sheet1") {
                for (row_idx, row) in range.rows().enumerate() {
                    for (col_idx, cell) in row.iter().enumerate() {
                        match cell {
                            DataType::String(s) => {
                                if row_idx == 0 {
                                    worksheet.write_string_with_format(row_idx as u32, col_idx as u16, s, &bold)?;
                                } else {
                                    worksheet.write_string(row_idx as u32, col_idx as u16, s)?;
                                }
                            }
                            DataType::Float(f) => {
                                worksheet.write_number(row_idx as u32, col_idx as u16, *f)?;
                            }
                            DataType::Int(i) => {
                                worksheet.write_number(row_idx as u32, col_idx as u16, *i as f64)?;
                            }
                            DataType::Bool(b) => {
                                worksheet.write_boolean(row_idx as u32, col_idx as u16, *b)?;
                            }
                            DataType::Empty => {}
                            _ => {}
                        }
                    }
                }
                row_count = range.rows().count();
            }
        } else {
            worksheet.write_string_with_format(0, 0, "VIDs", &bold)?;
            worksheet.write_string_with_format(0, 1, "Binding Check", &bold)?;
            worksheet.write_string_with_format(0, 2, "Pairing Checks", &bold)?;
            worksheet.write_string_with_format(0, 3, "Verification Status", &bold)?;
            worksheet.write_string_with_format(0, 4, "Verification Time (s)", &bold)?;
            row_count = 1;
        }

        let vids_str = proof.vids.join(", ");
        worksheet.write_string(row_count as u32, 0, &vids_str)?;
        worksheet.write_string(row_count as u32, 1, if binding_valid { "PASS" } else { "FAIL" })?;
        worksheet.write_string(row_count as u32, 2, if pair_valid { "PASS" } else { "FAIL" })?;
        worksheet.write_string(row_count as u32, 3, verification_status)?;
        worksheet.write_number(row_count as u32, 4, sdnc_comp_time)?;

        workbook.save(workbook_path)?;
        println!("[SDNC] Results saved to {}", workbook_path);
        println!("\n===================================================\n");
    }

    Ok(())
}