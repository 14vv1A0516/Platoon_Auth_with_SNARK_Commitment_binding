use ark_bls12_381::{Fr, G1Projective, G2Projective, G1Affine, Fq};
use ark_ec::Group; 
use ark_ff::{One, Zero};
use ark_poly::{univariate::DensePolynomial, DenseUVPolynomial, Polynomial};
use calamine::{DataType, Reader, Xlsx};
use rand::{rngs::StdRng, SeedableRng};
use rust_xlsxwriter::{Format, Workbook};
use std::{
    collections::HashMap,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    str::FromStr,
    sync::{Arc, Mutex},
    thread,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const THRESHOLD_SECS: u64 = 4;
const MAX_CONNECTIONS: usize = 50;
const T_POLY_COEFFS: [u64; 5] = [3, 2, 5, 17, 23];
const PRIME: &str = "52435875175126190479447740508185965837690552500527637822603658699938581184513";

#[derive(Debug, Clone)]
struct VehicleRecord {
    vid: String,
    pwd: String,
    vpr: Fr,
    g_p_s: G1Projective,
    rs: bool,
    ver_key: VerificationKey,
}

struct TA {
    rng: StdRng,
    t_poly: DensePolynomial<Fr>,
    pr_key: ProvingKey,
    ver_key: VerificationKey,
    records: HashMap<String, VehicleRecord>,
    key_gen_time: f64,
}

#[derive(Clone, Debug)]
struct ProvingKey {
    g1_s_powers: Vec<G1Projective>,
    g1_alpha_s_powers: Vec<G1Projective>,
    d: usize,
}

#[derive(Clone, Debug)]
struct VerificationKey {
    g2_alpha: G2Projective,
    g2_t_s: G2Projective,
}

impl TA {
    fn new() -> Self {
        let rng = StdRng::seed_from_u64(42);
        
        let s = Fr::from_str("33906745729994063203719074720577075759015371930561365796547114989545877980283").unwrap();
        let alpha = Fr::from_str("16071794038238227579780406771346934353932270800940733439609561847833525225718").unwrap();
        
        println!("╔══════════════════════════════════════════════════════════════╗");
        println!("║              TRUSTED SETUP PARAMETERS                      ║");
        println!("╚══════════════════════════════════════════════════════════════╝");
        println!("  s (secret):       {}", s);
        println!("  α (alpha):        {}", alpha);
        println!("  Prime (p):        {}", PRIME);
        println!();
        
        let t_poly = DensePolynomial::from_coefficients_vec(
            T_POLY_COEFFS.iter().map(|&c| Fr::from(c)).collect()
        );
        println!("┌──────────────────────────────────────────────────────────────┐");
        println!("│           TARGET POLYNOMIAL t(x)                          │");
        println!("├──────────────────────────────────────────────────────────────┤");
        for (i, coeff) in t_poly.coeffs.iter().enumerate() {
            println!("│  t(x) = {}x^{}                                      │", coeff, i);
        }
        println!("└──────────────────────────────────────────────────────────────┘");

        let d = 15;
        
        let t_s = t_poly.evaluate(&s);
        println!();
        println!("  t(s) = {}", t_s);
        println!();
        
        println!("╔══════════════════════════════════════════════════════════════╗");
        println!("║              PROVING KEY (Pr_key)                          ║");
        println!("╚══════════════════════════════════════════════════════════════╝");
        
        let mut g1_s_powers = Vec::new();
        let mut g1_alpha_s_powers = Vec::new();
        let mut s_power = Fr::one();

        let key_gen_start = Instant::now();
        
        println!("┌──────────────────────────────────────────────────────────────┐");
        println!("│  g1_s_powers = {{g^{{s^i}}}} for i = 0..{}                  │", d);
        println!("├──────────────────────────────────────────────────────────────┤");
        for i in 0..=d {
            let g_s_i = G1Projective::generator() * s_power;
            let g_alpha_s_i = G1Projective::generator() * (alpha * s_power);
            g1_s_powers.push(g_s_i);
            g1_alpha_s_powers.push(g_alpha_s_i);
            println!("│  i={:2}  g^{{s^{:2}}} = {:?} │", i, i, g_s_i);
            s_power *= s;
        }
        println!("└──────────────────────────────────────────────────────────────┘");
        
        println!();
        println!("┌──────────────────────────────────────────────────────────────┐");
        println!("│  g1_alpha_s_powers = {{g^{{α*s^i}}}} for i = 0..{}          │", d);
        println!("├──────────────────────────────────────────────────────────────┤");
        for (i, g) in g1_alpha_s_powers.iter().enumerate() {
            println!("│  i={:2}  g^{{α*s^{:2}}} = {:?} │", i, i, g);
        }
        println!("└──────────────────────────────────────────────────────────────┘");
        
        let key_gen_time = key_gen_start.elapsed().as_secs_f64();
        
        let g2_t_s = G2Projective::generator() * t_s;
        let g2_alpha = G2Projective::generator() * alpha;

        println!();
        println!("╔══════════════════════════════════════════════════════════════╗");
        println!("║              VERIFICATION KEY (Ver_key)                    ║");
        println!("╚══════════════════════════════════════════════════════════════╝");
        println!("  g^α  = {:?}", g2_alpha);
        println!("  g^t(s) = {:?}", g2_t_s);
        println!();
        
        println!("╔══════════════════════════════════════════════════════════════╗");
        println!("║              COMPUTATION TIMES                             ║");
        println!("╚══════════════════════════════════════════════════════════════╝");
        println!("  TA Key Gen Computation Time: {:.6} secs", key_gen_time);
        println!();
        
        Self {
            rng,
            t_poly,
            pr_key: ProvingKey { g1_s_powers, g1_alpha_s_powers, d },
            ver_key: VerificationKey { g2_alpha, g2_t_s },
            records: HashMap::new(),
            key_gen_time,
        }
    }
    
    fn parse_g1_projective(&self, g1_str: &str) -> G1Projective {
        let trimmed = g1_str.trim_matches(|c| c == '(' || c == ')');
        let coords: Vec<&str> = trimmed.split(',').collect();
        if coords.len() != 3 {
            panic!("Invalid G1Projective format: {}", g1_str);
        }
        let x = Fq::from_str(coords[0].trim()).unwrap();
        let y = Fq::from_str(coords[1].trim()).unwrap();
        let z = Fq::from_str(coords[2].trim()).unwrap();
        G1Projective::new(x, y, z)
    }
    
    fn append_to_excel(
        &self,
        file_path: &str,
        vid: &str,
        pwd: &str,
        vpr: &str,
        rs: bool,
        g2_alpha: &str,
        g2_t_s: &str,
        g_p_s: &str,
        key_gen_time: f64,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut workbook = Workbook::new();
        let worksheet = workbook.add_worksheet();
        let bold = Format::new().set_bold();

        let mut row_count = 0;
        if Path::new(file_path).exists() {
            let mut existing_workbook: Xlsx<_> = calamine::open_workbook(file_path)?;
            if let Some(Ok(range)) = existing_workbook.worksheet_range("Sheet1") {
                for (row_idx, row) in range.rows().enumerate() {
                    for (col_idx, cell) in row.iter().enumerate() {
                        if let DataType::String(s) = cell {
                            if row_idx == 0 {
                                worksheet.write_string_with_format(row_idx as u32, col_idx as u16, s, &bold)?;
                            } else {
                                worksheet.write_string(row_idx as u32, col_idx as u16, s)?;
                            }
                        }
                    }
                }
                row_count = range.rows().count();
            }
        } else {
            worksheet.write_string_with_format(0, 0, "VID", &bold)?;
            worksheet.write_string_with_format(0, 1, "Password", &bold)?;
            worksheet.write_string_with_format(0, 2, "VPR", &bold)?;
            worksheet.write_string_with_format(0, 3, "RS", &bold)?;
            worksheet.write_string_with_format(0, 4, "Verification Key (g^α)", &bold)?;
            worksheet.write_string_with_format(0, 5, "Verification Key (g^t(s))", &bold)?;
            worksheet.write_string_with_format(0, 6, "g^p(s)", &bold)?;
            worksheet.write_string_with_format(0, 7, "Key Gen Time (s)", &bold)?;
            row_count = 1;
        }

        let new_row = row_count as u32;
        worksheet.write_string(new_row, 0, vid)?;
        worksheet.write_string(new_row, 1, pwd)?;
        worksheet.write_string(new_row, 2, vpr)?;
        worksheet.write_boolean(new_row, 3, rs)?;
        worksheet.write_string(new_row, 4, g2_alpha)?;
        worksheet.write_string(new_row, 5, g2_t_s)?;
        worksheet.write_string(new_row, 6, g_p_s)?;
        worksheet.write_number(new_row, 7, key_gen_time)?;

        workbook.save(file_path)?;
        println!("[TA] Data appended to {}", file_path);
        Ok(())
    }
    
    fn handle_connection(&mut self, mut stream: TcpStream) {
        let mut buffer = [0; 8192];
        let mut pending_vid = String::new();
        
        loop {
            match stream.read(&mut buffer) {
                Ok(size) => {
                    if size == 0 {
                        println!("[TA] Connection closed by client");
                        break;
                    }
                    
                    println!("\n[TA] Received {} bytes from vehicle", size);
                    
                    let request = String::from_utf8_lossy(&buffer[..size]);
                    println!("[TA] Decoded request: {}", request);
                    
                    // Check if this is the 3rd exchange (starts with G_P:)
                    if request.starts_with("G_P:") {
                        println!("[TA] Processing 3rd exchange (g^p(s))");
                        self.handle_g_p_exchange(&mut stream, &request);
                        break;
                    } else {
                        // This is the 1st exchange (registration)
                        println!("[TA] Processing 1st exchange (registration)");
                        self.handle_registration_request(&mut stream, &request);
                        // Don't break - keep connection open for 3rd exchange
                    }
                }
                Err(e) => {
                    eprintln!("[TA] Error reading from stream: {}", e);
                    break;
                }
            }
        }
    }
    
    fn handle_registration_request(&mut self, stream: &mut TcpStream, request: &str) {
        let parts: Vec<&str> = request.split(',').collect();
        
        if parts.len() != 4 {
            eprintln!("[TA] Invalid registration request format");
            return;
        }
        
        let vid = parts[0].to_string();
        let pwd = parts[1].to_string();
        let vpr_str = parts[2];
        let t1 = parts[3].parse::<u64>().unwrap_or(0);
        
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        if current_time - t1 > THRESHOLD_SECS {
            eprintln!("[TA] Timestamp verification failed");
            return;
        }
        
        let vpr = Fr::from_str(vpr_str).unwrap_or_else(|_| {
            eprintln!("[TA] Failed to parse VPR");
            Fr::zero()
        });
        
        println!("\n[TA] Registration request from vehicle:");
        println!("  VID: {}", vid);
        println!("  VPR: {}", vpr);
        
        let t2 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        // Serialize proving key using affine coordinates (x,y)
        let pk_serialized = format!(
            "PK:{}:{}",
            self.pr_key.g1_s_powers.iter()
                .map(|g| {
                    let affine = G1Affine::from(*g);
                    format!("({},{})", affine.x, affine.y)
                })
                .collect::<Vec<_>>()
                .join(","),
            self.pr_key.g1_alpha_s_powers.iter()
                .map(|g| {
                    let affine = G1Affine::from(*g);
                    format!("({},{})", affine.x, affine.y)
                })
                .collect::<Vec<_>>()
                .join(",")
        );
        
        // Send response with t(x), VPR, Proving Key, T2
        let response = format!(
            "t(x):[{}]#VPR:{}#{}#T2:{}",
            self.t_poly.coeffs.iter()
                .map(|c| format!("{}", c))
                .collect::<Vec<_>>()
                .join(","),
            vpr,
            pk_serialized,
            t2
        );

        // Store temporary record (will be updated when g^p(s) arrives)
        let temp_record = VehicleRecord {
            vid: vid.clone(),
            pwd: pwd.clone(),
            vpr,
            g_p_s: G1Projective::zero(),
            rs: false,
            ver_key: self.ver_key.clone(),
        };
        self.records.insert(vid.clone(), temp_record);

        // Send response with length prefix
        let response_len = response.len() as u32;
        if let Err(e) = stream.write_all(&response_len.to_be_bytes()) {
            eprintln!("[TA] Failed to send length: {}", e);
            return;
        }
        if let Err(e) = stream.write_all(response.as_bytes()) {
            eprintln!("[TA] Failed to send response: {}", e);
            return;
        }
        println!("[TA] Registration response sent successfully");
        
        // Flush the stream to ensure data is sent
        let _ = stream.flush();
    }
    
    fn handle_g_p_exchange(&mut self, stream: &mut TcpStream, request: &str) {
        // Parse G_P:(x,y,z),timestamp
        // Find the comma separating G_P from timestamp
        let comma_pos = request.rfind(',').unwrap_or_else(|| {
            eprintln!("[TA] Invalid G_P format: no comma found");
            0
        });
        
        if comma_pos == 0 {
            eprintln!("[TA] Invalid G_P format");
            return;
        }
        
        let g_p_str = &request[4..comma_pos]; // Skip "G_P:"
        let t3 = request[comma_pos+1..].trim().parse::<u64>().unwrap_or(0);
        
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        if current_time - t3 > THRESHOLD_SECS {
            eprintln!("[TA] Timestamp verification failed for g^p(s)");
            return;
        }
        
        // Parse g^p(s) from string
        let g_p_s = self.parse_g1_projective(g_p_str);
        println!("[TA] Received g^p(s) from vehicle");
        
        // Find the most recent record without g_p_s
        let mut vid_to_update = None;
        for (vid, record) in self.records.iter() {
            if record.g_p_s == G1Projective::zero() && !record.rs {
                vid_to_update = Some(vid.clone());
                break;
            }
        }
        
        if let Some(ref vid) = vid_to_update {
            let record_data = if let Some(record) = self.records.get(vid) {
                Some((record.vid.clone(), record.pwd.clone(), record.vpr))
            } else {
                None
            };
            
            if let Some((vid_clone, pwd_clone, vpr_clone)) = record_data {
                if let Some(record) = self.records.get_mut(vid) {
                    record.g_p_s = g_p_s;
                    println!("[TA] Updated record for VID: {}", vid);
                    
                    // Store the updated record in Excel
                    let g_p_s_str = format!("({},{},{})", g_p_s.x, g_p_s.y, g_p_s.z);
                    let g2_alpha_str = format!("({},{},{})", self.ver_key.g2_alpha.x, self.ver_key.g2_alpha.y, self.ver_key.g2_alpha.z);
                    let g2_t_s_str = format!("({},{},{})", self.ver_key.g2_t_s.x, self.ver_key.g2_t_s.y, self.ver_key.g2_t_s.z);
                    
                    if let Err(e) = self.append_to_excel(
                        "ta_registrations.xlsx",
                        &vid_clone,
                        &pwd_clone,
                        &vpr_clone.to_string(),
                        false,
                        &g2_alpha_str,
                        &g2_t_s_str,
                        &g_p_s_str,
                        self.key_gen_time,
                    ) {
                        eprintln!("[TA] Error writing to Excel file: {}", e);
                    } else {
                        println!("[TA] Successfully stored data for VID: {}", vid_clone);
                    }
                }
                
                // Send acknowledgment with length prefix
                let ack = format!("ACK:REG_SUCCESS:T3:{}", 
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_secs()
                );
                
                println!("[TA] Sending ACK: {}", ack);
                
                let ack_len = ack.len() as u32;
                if let Err(e) = stream.write_all(&ack_len.to_be_bytes()) {
                    eprintln!("[TA] Failed to send ACK length: {}", e);
                    return;
                }
                if let Err(e) = stream.write_all(ack.as_bytes()) {
                    eprintln!("[TA] Failed to send ACK: {}", e);
                    return;
                }
                
                // Flush the stream
                let _ = stream.flush();
                println!("[TA] ACK sent for VID: {}", vid_clone);
            }
        } else {
            eprintln!("[TA] No pending registration found for g^p(s)");
            
            // Send error ACK
            let ack = format!("ACK:REG_FAILED:No pending registration");
            let ack_len = ack.len() as u32;
            let _ = stream.write_all(&ack_len.to_be_bytes());
            let _ = stream.write_all(ack.as_bytes());
            let _ = stream.flush();
        }
    }
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").expect("[TA] Failed to bind to address");
    println!("[TA] Server running on 127.0.0.1:8080");
    println!();
    
    let ta = Arc::new(Mutex::new(TA::new()));
    
    for stream in listener.incoming().take(MAX_CONNECTIONS) {
        let ta_clone = Arc::clone(&ta);
        
        thread::spawn(move || {
            let mut ta = ta_clone.lock().unwrap();
            match stream {
                Ok(stream) => {
                    println!("\n[TA] New connection from: {:?}", stream.peer_addr());
                    ta.handle_connection(stream);
                }
                Err(e) => eprintln!("[TA] Connection failed: {}", e),
            }
        });
    }
}