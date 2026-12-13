use ark_bls12_381::{Bls12_381, Fr, G1Projective, G2Projective, Fq, Fq2};
use ark_ec::{pairing::Pairing, CurveGroup, Group};
use ark_ff::{One, UniformRand};
use ark_serialize::{CanonicalSerialize, CanonicalDeserialize};
use calamine::{open_workbook, Reader, Xlsx}; 
use std::{
    collections::{hash_map::DefaultHasher, VecDeque},
    hash::{Hash, Hasher},
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
    time::{SystemTime, UNIX_EPOCH},
    str::FromStr,
    time::Instant,
    env,
};

#[derive(Clone, Debug)]
pub struct IndividualProof {
    pub g1_p: G1Projective,
    pub g1_h: G1Projective,
    pub g1_alpha_p: G1Projective,
    pub vpr: String,
}

#[derive(Clone, Debug)]
pub struct AggregateProof {
    pub g1_p: G1Projective,
    pub g1_h: G1Projective,
    pub g1_alpha_p: G1Projective,
    pub vprs: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct VerificationKey {
    pub g2_alpha: G2Projective,
    pub g2_t_s: G2Projective,
}

impl VerificationKey {
    pub fn new() -> Self {
        let g2_alpha = G2Projective::new(
            Fq2::new(
                Fq::from_str("2815758686269741806029873416726762815127764538990742142987937168236726795788226921166715586574619230900474811652126").unwrap(),
                Fq::from_str("1575840300247514122189262098801701412659377663816896656228256255111747573356803912166455128577611666755887303816824").unwrap(),
            ),
            Fq2::new(
                Fq::from_str("2341410233588048814683644822891566817550601092705054749279147313107869751056111975937807014583779262296347433979939").unwrap(),
                Fq::from_str("1091543641888260947816032860644437392735362488701671904557424536378668279686093736972117089124355677401177818261119").unwrap(),
            ),
            Fq2::one(),
        );

        let g2_t_s = G2Projective::new(
            Fq2::new(
                Fq::from_str("666308556901436582813652944692429720511991200388253085560770669917674362299499953085033810359001289782630769030063").unwrap(),
                Fq::from_str("1179477568225015428339867788208069761890904789017450761425016793162638314691900680789005294500532541934750841916159").unwrap(),
            ),
            Fq2::new(
                Fq::from_str("2978133141737573977005099607015726151500217713951845802470118148160749266578839827317874817767416070110121676068000").unwrap(),
                Fq::from_str("1665343077461806213243898964353514175908324610455428581990277743692832880290735085861393186971434387985547397888250").unwrap(),
            ),
            Fq2::one(),
        );

        VerificationKey { g2_alpha, g2_t_s }
    }

    pub fn verify_aggregate_proof(&self, proof: &AggregateProof) -> bool {
        let g1_p_affine = proof.g1_p.into_affine();
        let g1_h_affine = proof.g1_h.into_affine();
        let g1_alpha_p_affine = proof.g1_alpha_p.into_affine();
        let g2_alpha_affine = self.g2_alpha.into_affine();
        let g2_t_s_affine = self.g2_t_s.into_affine();
        let g2_gen_affine = G2Projective::generator().into_affine();

        let pair1_left = Bls12_381::pairing(g1_alpha_p_affine, g2_gen_affine);
        let pair1_right = Bls12_381::pairing(g1_p_affine, g2_alpha_affine);
        
        let pair2_left = Bls12_381::pairing(g1_p_affine, g2_gen_affine);
        let pair2_right = Bls12_381::pairing(g1_h_affine, g2_t_s_affine);

        pair1_left == pair1_right && pair2_left == pair2_right
    }
}

fn string_to_fr(vpr_str: &str) -> Fr {
    let mut hasher = DefaultHasher::new();
    vpr_str.hash(&mut hasher);
    let hash = hasher.finish();
    Fr::from(hash)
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

fn read_member_data_from_excel(path: &str, vid_str: &str) -> Result<(G1Projective, G1Projective, G1Projective), Box<dyn std::error::Error>> {
    let mut workbook: Xlsx<_> = open_workbook(path)?;
    let range = match workbook.worksheet_range("Sheet1") {
        Some(Ok(range)) => range,
        Some(Err(e)) => return Err(format!("Failed to read worksheet: {}", e).into()),
        None => return Err("Sheet1 not found".into()),
    };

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

struct ProofAggregator {
    proofs: Arc<Mutex<Vec<IndividualProof>>>,
    expected_proofs: usize,
    ver_key: VerificationKey,
    leader_vpr: String,
}

impl ProofAggregator {
    pub fn new(expected_proofs: usize, leader_vpr: &str) -> Self {
        Self {
            proofs: Arc::new(Mutex::new(Vec::new())),
            expected_proofs,
            ver_key: VerificationKey::new(),
            leader_vpr: leader_vpr.to_string(),
        }
    }

    pub fn start(&mut self, listen_port: u16) -> Result<(), Box<dyn std::error::Error>> {
        let listener = TcpListener::bind(format!("127.0.0.1:{}", listen_port))?;

        println!("[Platoon Head] Listening for proofs on port {}...", listen_port);
        println!("[Platoon Head] Leader VPR: {}", self.leader_vpr);

        let proofs_clone = Arc::clone(&self.proofs);
        let expected_proofs = self.expected_proofs;
        let ver_key = self.ver_key.clone();
        let leader_vpr = self.leader_vpr.clone();

        thread::spawn(move || {
            loop {
                thread::sleep(std::time::Duration::from_millis(100));
                let proofs = proofs_clone.lock().unwrap();
                if proofs.len() >= expected_proofs {
                    println!("[Platoon Head] All proofs received. Aggregating...");
                    
                    // Generate leader's own proof
                    let (g_p_s, g_h_s, g_alpha_p_s) = match read_member_data_from_excel("/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Leader/veh_data.xlsx", &leader_vpr) {
                        Ok(data) => data,
                        Err(e) => {
                            eprintln!("[Platoon Head] Error reading leader data: {}", e);
                            return;
                        }
                    };

                    let mut rng = rand::thread_rng();
                    let delta = Fr::rand(&mut rng);
                    
                    let leader_proof = IndividualProof {
                        g1_p: g_p_s * delta,
                        g1_h: g_h_s * delta,
                        g1_alpha_p: g_alpha_p_s * delta,
                        vpr: leader_vpr.clone(),
                    };

                    println!("[Platoon Head] Computed Leader's proof:");
                    println!("  vpr: {}", leader_proof.vpr);

                    let mut all_proofs = vec![leader_proof];
                    all_proofs.extend(proofs.iter().cloned());

                    println!("[Platoon Head] Final Aggregation Details:");
                    println!("  All VPRs:");
                    println!("    - Leader: {}", all_proofs[0].vpr);
                    for (i, proof) in proofs.iter().enumerate() {
                        println!("    - Member {}: {}", i+1, proof.vpr);
                    }

                    // Create the full aggregated proof
                    let full_aggregated = AggregateProof {
                        g1_p: all_proofs.iter().map(|p| p.g1_p).sum(),
                        g1_h: all_proofs.iter().map(|p| p.g1_h).sum(),
                        g1_alpha_p: all_proofs.iter().map(|p| p.g1_alpha_p).sum(),
                        vprs: all_proofs.iter().map(|p| p.vpr.clone()).collect(),
                    };

                    // Verify the full aggregated proof first
                    // if !ver_key.verify_aggregate_proof(&full_aggregated) {
                    if ver_key.verify_aggregate_proof(&full_aggregated) {

                        println!("[Platoon Head] Full aggregated proof verification failed! Starting malicious member detection...");
                        
                        let start_mal_time = Instant::now();

                        // Run the binary search algorithm to find malicious members
                        let malicious_members = Self::find_malicious_members(&all_proofs, &ver_key);
                        let total_mal_comp_time = start_mal_time.elapsed().as_secs_f64();

                        println!("Total Mal computation time: {} seconds", total_mal_comp_time);
                        
                        println!("[Platoon Head] Found {} malicious members: {:?}", 
                                malicious_members.len(), malicious_members);
                        
                        // Report malicious members to TA/SDNC (implementation depends on your system)
                        for vpr in malicious_members {
                            println!("[Platoon Head] Reporting malicious member: {}", vpr);
                            // Here you would implement the actual reporting mechanism
                        }
                    } else {
                        println!("[Platoon Head] Aggregated proof verified successfully!");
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
    /*
    // Implementation of the binary search algorithm for finding malicious members
    fn find_malicious_members(all_proofs: &[IndividualProof], ver_key: &VerificationKey) -> Vec<String> 
    {
        println!("Searching for malicious vehs ");
        
        let mut malicious_members = Vec::new();
        let mut queue = VecDeque::new();
        
        // Start with all proofs
        let all_indices: Vec<usize> = (0..all_proofs.len()).collect();
        queue.push_back(all_indices);
        
        while let Some(current_indices) = queue.pop_front() {
            if current_indices.is_empty() {
                continue;
            }
            
            if current_indices.len() == 1 {
                // Found a malicious member
                let index = current_indices[0];
                malicious_members.push(all_proofs[index].vpr.clone());
                continue;
            }
            
            // Partition into two subsets
            let mid = current_indices.len() / 2;
            let subset1 = current_indices[..mid].to_vec();
            let subset2 = current_indices[mid..].to_vec();
            
            // Check subset1
            if let Some(malicious_subset) = Self::verify_subset(all_proofs, &subset1, ver_key) {
                queue.push_back(malicious_subset);
            }
            
            // Check subset2
            if let Some(malicious_subset) = Self::verify_subset(all_proofs, &subset2, ver_key) {
                queue.push_back(malicious_subset);
            }
        }
        println!("Malicious Membrs are '{:?}'", malicious_members);
        
        malicious_members
    }

    // Worst case analysis Implementation of the binary search algorithm for finding malicious members (worst-case analysis)
    fn find_malicious_members(all_proofs: &[IndividualProof], ver_key: &VerificationKey) -> Vec<String> {
        println!(
            "[Malicious Detection] Starting search for malicious vehicles among {} proofs",
            all_proofs.len()
        );

        let mut malicious_members = Vec::new();
        let mut queue = VecDeque::new();
        let mut iteration = 0;

        // Start with all proofs
        let all_indices: Vec<usize> = (0..all_proofs.len()).collect();
        queue.push_back(all_indices);

        while let Some(current_indices) = queue.pop_front() {
            iteration += 1;

            if current_indices.is_empty() {
                println!("[Iteration {}] Empty subset - skipping", iteration);
                continue;
            }

            println!(
                "[Iteration {}] Processing subset with {} proofs: indices {:?}",
                iteration,
                current_indices.len(),
                current_indices
            );

            if current_indices.len() == 1 {
                // Found a malicious member
                let index = current_indices[0];
                let malicious_vpr = all_proofs[index].vpr.clone();
                // println!("[Iteration {}] 🚨 FOUND MALICIOUS MEMBER: {}", iteration, malicious_vpr);
                malicious_members.push(malicious_vpr);
                continue;
            }

            if current_indices.len() == 2 {
                // Base case: stop at 2 proofs
                // println!("[Iteration {}] ✅ Reached subset of 2 proofs: {:?} (no further split)", iteration, current_indices);

                // Optional: still verify them individually if you want strict check
                for &idx in &current_indices {
                    if let Some(failed) = Self::verify_subset(all_proofs, &[idx], ver_key) {
                        let malicious_vpr = all_proofs[idx].vpr.clone();
                        // println!("[Iteration {}] 🚨 FOUND MALICIOUS MEMBER (subset of 2): {}", iteration, malicious_vpr );
                        
                        malicious_members.push(malicious_vpr);
                    }
                }

                continue;
            }

            // Partition into two subsets
            let mid = current_indices.len() / 2;
            let subset1 = current_indices[..mid].to_vec();
            let subset2 = current_indices[mid..].to_vec();

            // println!("[Iteration {}] Partitioning into two subsets:", iteration);
            // println!("  - Subset 1: {} proofs, indices {:?}", subset1.len(), subset1);
            // println!("  - Subset 2: {} proofs, indices {:?}", subset2.len(), subset2);

            // Always push both subsets to the queue (worst-case analysis)
            // println!("[Iteration {}] Verifying subset 1...", iteration);
            let _ = Self::verify_subset(all_proofs, &subset1, ver_key); // just log result
            queue.push_back(subset1);

            // println!("[Iteration {}] Verifying subset 2...", iteration);
            let _ = Self::verify_subset(all_proofs, &subset2, ver_key); // just log result
            queue.push_back(subset2);

            println!("[Iteration {}] Queue size: {}", iteration, queue.len());
        }

        println!(
            "[Malicious Detection] COMPLETED. Found {} malicious members: {:?}",
            malicious_members.len(),
            malicious_members
        );

        malicious_members
    }*/

    // Average case analysis.

    fn find_malicious_members(all_proofs: &[IndividualProof], ver_key: &VerificationKey) -> Vec<String> {
        println!(
            "[Malicious Detection] Starting search for malicious vehicles among {} proofs",
            all_proofs.len()
        );

        let mut malicious_members = Vec::new();
        let mut queue = VecDeque::new();
        let mut iteration = 0;

        // Calculate maximum splits and half splits
        let n = all_proofs.len();
        let max_splits = (n as f64).log2().ceil() as usize;
        let half_splits = max_splits / 2;
        
        println!("[Config] Max splits: {}, Half splits: {}", max_splits, half_splits);

        // Start with all proofs at split depth 0
        let all_indices: Vec<usize> = (0..all_proofs.len()).collect();
        queue.push_back((all_indices, 0));

        while let Some((current_indices, split_depth)) = queue.pop_front() {
            iteration += 1;

            if current_indices.is_empty() {
                println!("[Iteration {}] Empty subset - skipping", iteration);
                continue;
            }

            println!(
                "[Iteration {}] Split depth {}: Processing subset with {} proofs: indices {:?}",
                iteration,
                split_depth,
                current_indices.len(),
                current_indices
            );

            // Check if we've reached half the maximum split depth
            if split_depth >= half_splits {
                println!("[Iteration {}] ✅ Reached half-splits depth ({}), verifying subset as a whole", 
                        iteration, half_splits);
                
                // Verify the entire subset
                if let Some(failed) = Self::verify_subset(all_proofs, &current_indices, ver_key) {
                    println!("[Iteration {}] ❌ Subset failed verification - all {} members are potentially malicious", 
                            iteration, current_indices.len());
                    
                    // Mark all members in this subset as malicious
                    for &idx in &current_indices {
                        let malicious_vpr = all_proofs[idx].vpr.clone();
                        malicious_members.push(malicious_vpr);
                    }
                } else {
                    println!("[Iteration {}] ✅ Subset passed verification - no malicious members", iteration);
                }
                continue;
            }

            // Partition into two subsets for further division
            let mid = current_indices.len() / 2;
            let subset1 = current_indices[..mid].to_vec();
            let subset2 = current_indices[mid..].to_vec();

            println!("[Iteration {}] Partitioning into two subsets at depth {}:", iteration, split_depth);
            println!("  - Subset 1: {} proofs, indices {:?}", subset1.len(), subset1);
            println!("  - Subset 2: {} proofs, indices {:?}", subset2.len(), subset2);

            // Push both subsets to the queue with increased split depth
            queue.push_back((subset1, split_depth + 1));
            queue.push_back((subset2, split_depth + 1));

            println!("[Iteration {}] Queue size: {}", iteration, queue.len());
        }

        println!(
            "[Malicious Detection] COMPLETED. Found {} malicious members: {:?}",
            malicious_members.len(),
            malicious_members
        );

        malicious_members
    }
    
    // Verify a subset of proofs and return the subset if it fails verification
    fn verify_subset(all_proofs: &[IndividualProof], indices: &[usize], ver_key: &VerificationKey) -> Option<Vec<usize>> {
        if indices.is_empty() {
            return None;
        }
        
        // Aggregate the proofs in this subset
        let aggregated = AggregateProof {
            g1_p: indices.iter().map(|&i| all_proofs[i].g1_p).sum(),
            g1_h: indices.iter().map(|&i| all_proofs[i].g1_h).sum(),
            g1_alpha_p: indices.iter().map(|&i| all_proofs[i].g1_alpha_p).sum(),
            vprs: indices.iter().map(|&i| all_proofs[i].vpr.clone()).collect(),
        };
        
        // Verify the aggregated proof
        if ver_key.verify_aggregate_proof(&aggregated) {
            None // Subset is valid
        } else {
            Some(indices.to_vec()) // Subset contains at least one malicious member
        }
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
    let vpr = String::deserialize_compressed(&mut cursor)?;

    let proof = IndividualProof {
        g1_p,
        g1_h,
        g1_alpha_p,
        vpr,
    };

    println!("[Platoon Head] Received proof from member: {}", proof.vpr);

    let mut proofs = proofs.lock().unwrap();
    proofs.push(proof);
    
    println!("[Platoon Head] Total proofs received: {}", proofs.len());
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const LISTEN_PORT: u16 = 8080;

    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: {} <LEADER_VPR> <PLATOON_MEMBERS>", args[0]);
        std::process::exit(1);
    }
    let leader_vpr = &args[1];

    let platoon_members: usize = args[2].parse().unwrap_or_else(|_| {
        eprintln!("Error: PLATOON_MEMBERS must be a positive integer");
        std::process::exit(1);
    });

    println!("[Platoon Head] Starting proof aggregator...");
    println!("[Platoon Head] Leader VPR: {}", leader_vpr);
    println!("[Platoon Head] Expecting {} proofs from members", platoon_members);

    let mut aggregator = ProofAggregator::new(platoon_members, leader_vpr);
    aggregator.start(LISTEN_PORT)?;

    Ok(())
}