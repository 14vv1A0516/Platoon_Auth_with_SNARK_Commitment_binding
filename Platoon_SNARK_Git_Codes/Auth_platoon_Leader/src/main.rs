use ark_bls12_381::{Fr, G1Projective, Fq};
use ark_ec::Group; 
use ark_ff::{UniformRand, PrimeField};
use ark_serialize::{CanonicalSerialize, CanonicalDeserialize};
use calamine::{open_workbook, Reader, Xlsx};
use sha2::{Sha256, Digest};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
    time::{SystemTime, UNIX_EPOCH, Instant},
    str::FromStr,
    env,
};

#[derive(Clone, Debug)]
pub struct IndividualProof {
    pub g1_p: G1Projective,
    pub g1_h: G1Projective,
    pub g1_alpha_p: G1Projective,
    pub a_k: G1Projective,
    pub h_hash: Fr,
    pub vid: String,  // VID from member
}

#[derive(Clone, Debug)]
pub struct AggregateProof {
    pub g1_p: G1Projective,
    pub g1_h: G1Projective,
    pub g1_alpha_p: G1Projective,
    pub p_delta_prime: G1Projective,
    pub hash_list: Vec<Fr>,
    pub vids: Vec<String>,  // VIDs for SDNC lookup
    pub timestamp: u64,
}

fn compute_hash(
    g_p_s: &G1Projective,
    g_h_s: &G1Projective,
    g_alpha_p_s: &G1Projective,
    vpr: &str,
) -> Fr {
    let mut hasher = Sha256::new();
    
    let mut buffer = Vec::new();
    g_p_s.serialize_compressed(&mut buffer).unwrap();
    hasher.update(&buffer);
    
    buffer.clear();
    g_h_s.serialize_compressed(&mut buffer).unwrap();
    hasher.update(&buffer);
    
    buffer.clear();
    g_alpha_p_s.serialize_compressed(&mut buffer).unwrap();
    hasher.update(&buffer);
    
    hasher.update(vpr.as_bytes());
    
    let result = hasher.finalize();
    let mut hash_bytes = [0u8; 32];
    hash_bytes.copy_from_slice(&result[..32]);
    Fr::from_le_bytes_mod_order(&hash_bytes)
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

fn read_member_data_from_excel(path: &str, vid_str: &str) -> Result<(G1Projective, G1Projective, G1Projective, String), Box<dyn std::error::Error>> {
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
            let vpr = row[2].to_string();
            let g_p_s = parse_g1_point(&row[3].to_string())?;
            let g_h_s = parse_g1_point(&row[4].to_string())?;
            let g_alpha_p_s = parse_g1_point(&row[5].to_string())?;
            return Ok((g_p_s, g_h_s, g_alpha_p_s, vpr));
        }
    }
    Err(format!("VID '{}' not found in Excel file", vid_str).into())
}

struct ProofAggregator {
    proofs: Arc<Mutex<Vec<IndividualProof>>>,
    expected_proofs: usize,
    rsu_address: String,
    leader_vid: String,
    excel_path: String,
}

impl ProofAggregator {
    pub fn new(expected_proofs: usize, rsu_address: &str, leader_vid: &str, excel_path: &str) -> Self {
        Self {
            proofs: Arc::new(Mutex::new(Vec::new())),
            expected_proofs,
            rsu_address: rsu_address.to_string(),
            leader_vid: leader_vid.to_string(),
            excel_path: excel_path.to_string(),
        }
    }

    pub fn start(&mut self, listen_port: u16) -> Result<(), Box<dyn std::error::Error>> {
        let listener = TcpListener::bind(format!("127.0.0.1:{}", listen_port))?;
        println!("[Platoon Head] Listening for proofs on port {}...", listen_port);
        println!("[Platoon Head] Leader VID: {}", self.leader_vid);

        let proofs_clone = Arc::clone(&self.proofs);
        let expected_proofs = self.expected_proofs;
        let rsu_address = self.rsu_address.clone();
        let leader_vid = self.leader_vid.clone();
        let excel_path = self.excel_path.clone();

        thread::spawn(move || {
            loop {
                thread::sleep(std::time::Duration::from_millis(100));
                let proofs = proofs_clone.lock().unwrap();
                if proofs.len() >= expected_proofs {
                    println!("[Platoon Head] All proofs received. Aggregating...");
                    
                    // Generate leader's own proof
                    let (g_p_s, g_h_s, g_alpha_p_s, leader_vpr) = match read_member_data_from_excel(
                        &excel_path,
                        &leader_vid
                    ) {
                        Ok(data) => data,
                        Err(e) => {
                            eprintln!("[Platoon Head] Error reading leader data: {}", e);
                            return;
                        }
                    };
                    
                    let mut rng = rand::thread_rng();

                    let leader_proof_comp_start_time = Instant::now();
                    let delta = Fr::rand(&mut rng);
                    
                    let h_hash = compute_hash(&g_p_s, &g_h_s, &g_alpha_p_s, &leader_vpr);
                    let delta_prime = delta + h_hash;
                    let a_k = g_p_s * delta_prime;
                    
                    let leader_proof = IndividualProof {
                        g1_p: g_p_s * delta,
                        g1_h: g_h_s * delta,
                        g1_alpha_p: g_alpha_p_s * delta,
                        a_k,
                        h_hash,
                        vid: leader_vid.clone(),
                    };
                    let leader_comp_time = leader_proof_comp_start_time.elapsed().as_secs_f64();
                    println!("[Platoon Head] Leader's proof comp time: {} sec", leader_comp_time);
                    println!("  vid: {}", leader_proof.vid);

                    
                    let mut all_proofs = vec![leader_proof];
                    all_proofs.extend(proofs.iter().cloned());

                    // Collect VIDs for SDNC lookup
                    let mut vid_list = vec![leader_vid.clone()];
                    for proof in proofs.iter() {
                        vid_list.push(proof.vid.clone());
                    }

                    println!("[Platoon Head] Final Aggregation Details:");
                    // println!("  All VIDs: {:?}", vid_list);

                    let current_timestamp = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_secs();

                    let leader_aggre_proofs_start_time = Instant::now();
                    
                    let aggregated = AggregateProof {
                        g1_p: all_proofs.iter().map(|p| p.g1_p).sum(),
                        g1_h: all_proofs.iter().map(|p| p.g1_h).sum(),
                        g1_alpha_p: all_proofs.iter().map(|p| p.g1_alpha_p).sum(),
                        p_delta_prime: all_proofs.iter().map(|p| p.a_k).sum(),
                        hash_list: all_proofs.iter().map(|p| p.h_hash).collect(),
                        vids: vid_list,
                        timestamp: current_timestamp,
                    };
                    
                    let leader_aggre_comp_time = leader_aggre_proofs_start_time.elapsed().as_secs_f64();
                    println!("**** [Platoon Head] Leader proofs aggregation comp time: {} sec", leader_aggre_comp_time);
                    
                    //println!("[Platoon Head] Sending to RSU with VIDs: {:?}", aggregated.vids);

                    match send_to_rsu(&rsu_address, &aggregated) {
                        Ok(status) => {
                            println!("\n[Platoon Head] SDNC verification status: {:?}", status);
                            println!("\n==========================================\n");
                            if status == "FAIL" {
                                eprintln!("[Platoon Head] SDNC rejected the aggregated proof!");
                            }
                        }
                        Err(e) => eprintln!("[Platoon Head] Error sending to SDNC: {}", e),
                    }
                    break;
                }
            }
        });

        for stream in listener.incoming() {
            let proofs = Arc::clone(&self.proofs);
            match stream {
                Ok(stream) => {
                    thread::spawn(move || {
                        if let Err(e) = handle_client(stream, proofs) {
                            eprintln!("[Platoon Head] Client handler error: {}", e);
                        }
                    });
                }
                Err(e) => {
                    eprintln!("[Platoon Head] Connection failed: {}", e);
                }
            }
        }

        Ok(())
    }
}

fn handle_client(
    mut stream: TcpStream,
    proofs: Arc<Mutex<Vec<IndividualProof>>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut buffer = Vec::new();
    stream.read_to_end(&mut buffer)?;

    let mut cursor = std::io::Cursor::new(&buffer);
    
    let g1_p = G1Projective::deserialize_compressed(&mut cursor)?;
    let g1_h = G1Projective::deserialize_compressed(&mut cursor)?;
    let g1_alpha_p = G1Projective::deserialize_compressed(&mut cursor)?;
    let a_k = G1Projective::deserialize_compressed(&mut cursor)?;
    let h_hash = Fr::deserialize_compressed(&mut cursor)?;
    let vid = String::deserialize_compressed(&mut cursor)?;

    let proof = IndividualProof {
        g1_p,
        g1_h,
        g1_alpha_p,
        a_k,
        h_hash,
        vid,
    };

    println!("[Platoon Head] Received proof from member:");
    println!("  vid: {}", proof.vid);

    let mut proofs = proofs.lock().unwrap();
    proofs.push(proof);
    
    println!("[Platoon Head] Total proofs received: {}", proofs.len());
    Ok(())
}

fn send_to_rsu(rsu_address: &str, proof: &AggregateProof) -> Result<String, Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect(rsu_address)?;
    let mut serialized = Vec::new();
    
    proof.g1_p.serialize_compressed(&mut serialized)?;
    proof.g1_h.serialize_compressed(&mut serialized)?;
    proof.g1_alpha_p.serialize_compressed(&mut serialized)?;
    proof.p_delta_prime.serialize_compressed(&mut serialized)?;
    
    (proof.hash_list.len() as u32).serialize_compressed(&mut serialized)?;
    for h in &proof.hash_list {
        h.serialize_compressed(&mut serialized)?;
    }
    
    (proof.vids.len() as u32).serialize_compressed(&mut serialized)?;
    for vid in &proof.vids {
        vid.serialize_compressed(&mut serialized)?;
    }
    
    proof.timestamp.serialize_compressed(&mut serialized)?;
    
    let len = serialized.len() as u32;
    let start_auth_latency = Instant::now();

    stream.write_all(&len.to_be_bytes())?;
    stream.write_all(&serialized)?;
    stream.flush()?;
    
    println!("[Platoon Head] Successfully sent aggregated proof to RSU");

    let mut response = [0u8; 4]; 
    stream.read_exact(&mut response)?;
    let status = String::from_utf8(response.to_vec())?;
    
    let auth_latency = start_auth_latency.elapsed().as_secs_f64();
    println!("Auth_Latency: {} seconds", auth_latency);

    Ok(status)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const RSU_ADDRESS: &str = "127.0.0.1:8001";
    const LISTEN_PORT: u16 = 8080;

    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: {} <LEADER_VID> <PLATOON_MEMBERS>", args[0]);
        std::process::exit(1);
    }
    let leader_vid = &args[1];
    let platoon_members: usize = args[2].parse().unwrap_or_else(|_| {
        eprintln!("Error: PLATOON_MEMBERS must be a positive integer");
        std::process::exit(1);
    });

    let excel_path = "/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_ZKP_Auth_Protocol_Git_June19/Auth_platoon_Leader/veh_data.xlsx";

    println!("[Platoon Head] Starting proof aggregator...");
    println!("[Platoon Head] Leader VID: {}", leader_vid);
    println!("[Platoon Head] Expecting {} proofs from members", platoon_members);
    println!("[Platoon Head] Reading vehicle data from: {}", excel_path);

    let mut aggregator = ProofAggregator::new(platoon_members, RSU_ADDRESS, leader_vid, excel_path);
    aggregator.start(LISTEN_PORT)?;

    Ok(())
}