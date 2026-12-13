use ark_bls12_381::{Bls12_381, Fr, G1Projective, G2Projective, Fq, Fq2};
use ark_ec::{pairing::Pairing, CurveGroup, Group};
use ark_ff::{One, UniformRand}; 
use ark_serialize::{CanonicalSerialize, SerializationError};
use calamine::{open_workbook, Reader, Xlsx};
use std::{env, net::TcpStream, io::Write, time::Instant};
use std::str::FromStr;
use std::error::Error;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::{thread, time::Duration};

#[derive(Clone, Debug)]
pub struct IndividualProof {
    pub g1_p: G1Projective,
    pub g1_h: G1Projective,
    pub g1_alpha_p: G1Projective,
    pub vpr: String,
}
/*
#[derive(Clone, Debug)]
pub struct VerificationKey {
    pub g2_alpha: G2Projective,
    pub g2_t_s: G2Projective,
}

impl VerificationKey {
    pub fn new() -> Self {
        VerificationKey {
            g2_alpha: G2Projective::new(
                Fq2::new(
                    Fq::from_str("2815758686269741806029873416726762815127764538990742142987937168236726795788226921166715586574619230900474811652126").unwrap(),
                    Fq::from_str("1575840300247514122189262098801701412659377663816896656228256255111747573356803912166455128577611666755887303816824").unwrap(),
                ),
                Fq2::new(
                    Fq::from_str("2341410233588048814683644822891566817550601092705054749279147313107869751056111975937807014583779262296347433979939").unwrap(),
                    Fq::from_str("1091543641888260947816032860644437392735362488701671904557424536378668279686093736972117089124355677401177818261119").unwrap(),
                ),
                Fq2::one(),
            ),
            g2_t_s: G2Projective::new(
                Fq2::new(
                    Fq::from_str("666308556901436582813652944692429720511991200388253085560770669917674362299499953085033810359001289782630769030063").unwrap(),
                    Fq::from_str("1179477568225015428339867788208069761890904789017450761425016793162638314691900680789005294500532541934750841916159").unwrap(),
                ),
                Fq2::new(
                    Fq::from_str("2978133141737573977005099607015726151500217713951845802470118148160749266578839827317874817767416070110121676068000").unwrap(),
                    Fq::from_str("1665343077461806213243898964353514175908324610455428581990277743692832880290735085861393186971434387985547397888250").unwrap(),
                ),
                Fq2::one(),
            ),
        }
    }
    /*
    pub fn verify_proof(&self, proof: &IndividualProof) -> bool {
        let g1_p_affine = proof.g1_p.into_affine();
        let g1_h_affine = proof.g1_h.into_affine();
        let g1_alpha_p_affine = proof.g1_alpha_p.into_affine();
        let g2_alpha_affine = self.g2_alpha.into_affine();
        let g2_t_s_affine = self.g2_t_s.into_affine();
        let g2_gen_affine = G2Projective::generator().into_affine();

        // Pairing check 1: e(g1_alpha_p, g2) == e(g1_p, g2_alpha)
        let pair1_left = Bls12_381::pairing(g1_alpha_p_affine, g2_gen_affine);
        let pair1_right = Bls12_381::pairing(g1_p_affine, g2_alpha_affine);
        
        // Pairing check 2: e(g1_p, g2) == e(g1_h, g2_t_s)
        let pair2_left = Bls12_381::pairing(g1_p_affine, g2_gen_affine);
        let pair2_right = Bls12_381::pairing(g1_h_affine, g2_t_s_affine);

        pair1_left == pair1_right && pair2_left == pair2_right
    } */
}
*/
fn string_to_fr(vpr_str: &str) -> Fr {
    let mut hasher = DefaultHasher::new();
    vpr_str.hash(&mut hasher);
    let hash = hasher.finish();
    Fr::from(hash)
}

impl CanonicalSerialize for IndividualProof {
    fn serialize_with_mode<W: ark_serialize::Write>(
        &self,
        mut writer: W,
        compress: ark_serialize::Compress,
    ) -> Result<(), SerializationError> {
        self.g1_p.serialize_with_mode(&mut writer, compress)?;
        self.g1_h.serialize_with_mode(&mut writer, compress)?;
        self.g1_alpha_p.serialize_with_mode(&mut writer, compress)?;
        self.vpr.serialize_with_mode(&mut writer, compress)
    }

    fn serialized_size(&self, compress: ark_serialize::Compress) -> usize {
        self.g1_p.serialized_size(compress) +
        self.g1_h.serialized_size(compress) +
        self.g1_alpha_p.serialized_size(compress) +
        self.vpr.serialized_size(compress) 
        }
}

fn read_member_data_from_excel(path: &str, vid_str: &str) -> Result<(G1Projective, G1Projective, G1Projective), Box<dyn Error>> {
    let mut workbook: Xlsx<_> = open_workbook(path)?;
    let range = match workbook.worksheet_range("Sheet1") {
        Some(Ok(range)) => range,
        Some(Err(e)) => return Err(format!("Failed to read worksheet: {}", e).into()),
        None => return Err("Sheet1 not found".into()),
    };
    println!("Searching for vid '{}' in sheet", vid_str);
 
    for row in range.rows().skip(1) { 
        let row_vid = row[0].to_string();
        
        if row_vid == vid_str {
            let g_p_s = parse_g1_point(&row[3].to_string())?;
            let g_h_s = parse_g1_point(&row[4].to_string())?;
            let g_alpha_p_s = parse_g1_point(&row[5].to_string())?;
            return Ok((g_p_s, g_h_s, g_alpha_p_s));
        }
    }
    Err(format!("VPR '{}' not found in Excel file", vid_str).into())
}

fn parse_g1_point(point_str: &str) -> Result<G1Projective, Box<dyn Error>> {
    let clean_str = point_str.trim_matches(|c| c == '(' || c == ')');
    let coords: Vec<&str> = clean_str.split(',').collect();
    if coords.len() != 3 {
        return Err("Invalid point format".into());
    }
    
    let x = Fq::from_str(coords[0].trim()).map_err(|_| "Failed to parse x coordinate")?;
    let y = Fq::from_str(coords[1].trim()).map_err(|_| "Failed to parse y coordinate")?;
    let z = Fq::from_str(coords[2].trim()).map_err(|_| "Failed to parse z coordinate")?;
    
    Ok(G1Projective::new(x, y, z))
}


fn try_connect(addr: &str) -> TcpStream {
    loop {
        match TcpStream::connect(addr) {
            Ok(stream) => {
                println!("Connected to Head at {}", addr);
                return stream;
            }
            Err(e) => {
                println!("Failed to connect: {}. Retrying...", e);
                thread::sleep(Duration::from_secs(1));
            }
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <VPR>", args[0]);
        std::process::exit(1);
    }
    let vpr_str = &args[1];
    println!("Member VPR: {}", vpr_str);

    let (g_p_s, g_h_s, g_alpha_p_s) = read_member_data_from_excel("/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/veh_data.xlsx", vpr_str)?;
    
    let start_time = Instant::now();

    let mut rng = rand::thread_rng();
    let delta = Fr::rand(&mut rng);
    
    let g1_p = g_p_s * delta;
    let g1_h = g_h_s * delta;
    let g1_alpha_p = g_alpha_p_s * delta;
    
    let comp_time = start_time.elapsed().as_secs_f64();
    
    let proof = IndividualProof {
        g1_p,
        g1_h,
        g1_alpha_p,
        vpr: vpr_str.to_string(),
    };

    // PRINT THE PROOF COMPONENTS
    println!("Computed Proof:");
    // println!("g1_p: {:?}", proof.g1_p);
    // println!("g1_h: {:?}", proof.g1_h);
    // println!("g1_alpha_p: {:?}", proof.g1_alpha_p);
    // println!("vpr: {}", proof.vpr);
    println!("Proof memb computation time: {} seconds", comp_time);

    // Verify the proof before sending
    // let ver_key = VerificationKey::new();
    // let is_valid = ver_key.verify_proof(&proof);
    // println!("Proof verification result: {}", if is_valid { "VALID" } else { "INVALID" });
    
    // if !is_valid {
    //     return Err("Proof failed verification".into());
    // }

    let mut stream = try_connect("127.0.0.1:8080"); // 127.0.0.1 10.0.0.50
    let mut serialized = Vec::new(); 
    
    proof.serialize_compressed(&mut serialized)
        .map_err(|e| format!("Serialization failed: {}", e))?;
    
    stream.write_all(&serialized)?;
    println!("Proof sent to leader");
    Ok(())
}