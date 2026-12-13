# With only VPR hash

use ark_bls12_381::{Fr, G1Projective, Fq};
use ark_ec::Group;
use ark_ff::{UniformRand, PrimeField};
use ark_serialize::{CanonicalSerialize, SerializationError};
use calamine::{open_workbook, Reader, Xlsx};
use sha2::{Sha256, Digest};
use std::{env, net::TcpStream, io::Write, time::Instant};
use std::str::FromStr;
use std::error::Error;
use std::{thread, time::Duration};

#[derive(Clone, Debug)]
pub struct IndividualProof {
    pub g1_p: G1Projective,
    pub g1_h: G1Projective,
    pub g1_alpha_p: G1Projective,
    pub a_k: G1Projective,
    pub h_hash: Fr,
    pub vid: String,  // Store VID, not VPR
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
        self.a_k.serialize_with_mode(&mut writer, compress)?;
        self.h_hash.serialize_with_mode(&mut writer, compress)?;
        self.vid.serialize_with_mode(&mut writer, compress)
    }

    fn serialized_size(&self, compress: ark_serialize::Compress) -> usize {
        self.g1_p.serialized_size(compress) +
        self.g1_h.serialized_size(compress) +
        self.g1_alpha_p.serialized_size(compress) +
        self.a_k.serialized_size(compress) +
        self.h_hash.serialized_size(compress) +
        self.vid.serialized_size(compress)
    }
}

fn read_member_data_from_excel(path: &str, vid_str: &str) -> Result<(G1Projective, G1Projective, G1Projective, String), Box<dyn Error>> {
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
            let vpr = row[2].to_string();
            let g_p_s = parse_g1_point(&row[3].to_string())?;
            let g_h_s = parse_g1_point(&row[4].to_string())?;
            let g_alpha_p_s = parse_g1_point(&row[5].to_string())?;
            return Ok((g_p_s, g_h_s, g_alpha_p_s, vpr));
        }
    }
    Err(format!("VID '{}' not found in Excel file", vid_str).into())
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

/// Simplified hash function: only hashes the VPR (Vehicle Pseudonym)
/// This is faster than hashing all group elements
fn compute_hash(vpr: &str) -> Fr {
    let mut hasher = Sha256::new();
    hasher.update(vpr.as_bytes());
    
    let result = hasher.finalize();
    let mut hash_bytes = [0u8; 32];
    hash_bytes.copy_from_slice(&result[..32]);
    Fr::from_le_bytes_mod_order(&hash_bytes)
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
        eprintln!("Usage: {} <VID>", args[0]);
        std::process::exit(1);
    }
    let vid_str = &args[1];
    println!("Member VID: {}", vid_str);
        
    let (g_p_s, g_h_s, g_alpha_p_s, vpr) = read_member_data_from_excel(
        "/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_ZKP_Auth_Protocol_Git_June19/Auth_platoon_Member/veh_data.xlsx",
        vid_str
    )?;
    
    let mut rng = rand::thread_rng();
    let delta = Fr::rand(&mut rng);
    
    let start_time = Instant::now();
    
    let g1_p = g_p_s * delta;
    let g1_h = g_h_s * delta;
    let g1_alpha_p = g_alpha_p_s * delta;
    
    let start_hash_time = Instant::now();

    // Simplified hash: only VPR
    let h_hash = compute_hash(&vpr);
    let comp_hash_time = start_hash_time.elapsed().as_secs_f64();
    
    println!("#### Hash computation time: {} seconds", comp_hash_time);

    let delta_prime = delta + h_hash;
    let a_k = g_p_s * delta_prime;
    
    let comp_time = start_time.elapsed().as_secs_f64();
    
    let proof = IndividualProof {
        g1_p,
        g1_h,
        g1_alpha_p,
        a_k,
        h_hash,
        vid: vid_str.to_string(),
    };

    println!("Computed Proof:");
    println!("g1_p: {:?}", proof.g1_p);
    println!("g1_h: {:?}", proof.g1_h);
    println!("g1_alpha_p: {:?}", proof.g1_alpha_p);
    println!("a_k: {:?}", proof.a_k);
    println!("h_hash: {:?}", proof.h_hash);
    println!("vid: {}", proof.vid);
    println!("Proof computation time: {} seconds", comp_time);

    let mut stream = try_connect("127.0.0.1:8080");
    let mut serialized = Vec::new(); 
    
    proof.serialize_compressed(&mut serialized)
        .map_err(|e| format!("Serialization failed: {}", e))?;
    
    stream.write_all(&serialized)?;
    println!("Proof sent to leader");
    Ok(())

# With all in compute hash

use ark_bls12_381::{Fr, G1Projective, Fq};
use ark_ec::Group;
use ark_ff::{UniformRand, PrimeField};
use ark_serialize::{CanonicalSerialize, SerializationError};
use calamine::{open_workbook, Reader, Xlsx};
use sha2::{Sha256, Digest};
use std::{env, net::TcpStream, io::Write, time::Instant};
use std::str::FromStr;
use std::error::Error;
use std::{thread, time::Duration};

#[derive(Clone, Debug)]
pub struct IndividualProof {
    pub g1_p: G1Projective,
    pub g1_h: G1Projective,
    pub g1_alpha_p: G1Projective,
    pub a_k: G1Projective,
    pub h_hash: Fr,
    pub vid: String,  // Store VID, not VPR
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
        self.a_k.serialize_with_mode(&mut writer, compress)?;
        self.h_hash.serialize_with_mode(&mut writer, compress)?;
        self.vid.serialize_with_mode(&mut writer, compress)
    }

    fn serialized_size(&self, compress: ark_serialize::Compress) -> usize {
        self.g1_p.serialized_size(compress) +
        self.g1_h.serialized_size(compress) +
        self.g1_alpha_p.serialized_size(compress) +
        self.a_k.serialized_size(compress) +
        self.h_hash.serialized_size(compress) +
        self.vid.serialized_size(compress)
    }
}

fn read_member_data_from_excel(path: &str, vid_str: &str) -> Result<(G1Projective, G1Projective, G1Projective, String), Box<dyn Error>> {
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
            let vpr = row[2].to_string();
            let g_p_s = parse_g1_point(&row[3].to_string())?;
            let g_h_s = parse_g1_point(&row[4].to_string())?;
            let g_alpha_p_s = parse_g1_point(&row[5].to_string())?;
            return Ok((g_p_s, g_h_s, g_alpha_p_s, vpr));
        }
    }
    Err(format!("VID '{}' not found in Excel file", vid_str).into())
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
        eprintln!("Usage: {} <VID>", args[0]);
        std::process::exit(1);
    }
    let vid_str = &args[1];
    println!("Member VID: {}", vid_str);
        
    let (g_p_s, g_h_s, g_alpha_p_s, vpr) = read_member_data_from_excel(
        "/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_ZKP_Auth_Protocol_Git_June19/Auth_platoon_Member/veh_data.xlsx",
        vid_str
    )?;
    
    let mut rng = rand::thread_rng();
    let delta = Fr::rand(&mut rng);
    
    let start_time = Instant::now();

    
    let g1_p = g_p_s * delta;
    let g1_h = g_h_s * delta;
    let g1_alpha_p = g_alpha_p_s * delta;
    
    let h_hash = compute_hash(&g_p_s, &g_h_s, &g_alpha_p_s, &vpr);
    // let h_hash = compute_hash(&vpr);
    
    let delta_prime = delta + h_hash;
    let a_k = g_p_s * delta_prime;
    
    let comp_time = start_time.elapsed().as_secs_f64();
    
    let proof = IndividualProof {
        g1_p,
        g1_h,
        g1_alpha_p,
        a_k,
        h_hash,
        vid: vid_str.to_string(),
    };

    println!("Computed Proof:");
    println!("g1_p: {:?}", proof.g1_p);
    println!("g1_h: {:?}", proof.g1_h);
    println!("g1_alpha_p: {:?}", proof.g1_alpha_p);
    println!("a_k: {:?}", proof.a_k);
    println!("h_hash: {:?}", proof.h_hash);
    println!("vid: {}", proof.vid);
    println!("Proof computation time: {} seconds", comp_time);

    let mut stream = try_connect("127.0.0.1:8080");
    let mut serialized = Vec::new(); 
    
    proof.serialize_compressed(&mut serialized)
        .map_err(|e| format!("Serialization failed: {}", e))?;
    
    stream.write_all(&serialized)?;
    println!("Proof sent to leader");
    Ok(())
}

[package]
name = "Auth_platoon_Member"
version = "0.1.0"
edition = "2024"

[dependencies]
ark-bls12-381 = "0.4"
ark-serialize = "0.4"
ark-ff = "0.4"
ark-ec = "0.4"
calamine = "0.19"
rand = "0.8"
sha2 = "0.10"  # Add this dependency

}
