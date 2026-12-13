use ark_bls12_381::{Fr, G1Projective, G1Affine, Fq};
use ark_ff::{UniformRand, PrimeField, Zero};
use ark_ec::VariableBaseMSM;
use rand::{distributions::Alphanumeric, Rng};
use sha2::{Sha256, Digest};
use std::{ 
    io::{Read, Write}, 
    net::{TcpStream},
    time::{SystemTime, UNIX_EPOCH, Instant, Duration},
    str::FromStr,
};
use std::path::Path; 
use rust_xlsxwriter::{Workbook, Format}; 
use calamine::{Reader, open_workbook, DataType, Xlsx};

// Parse G1 affine points from string (x,y)
fn parse_g1_affine_points(data: &str) -> Vec<G1Affine> {
    let mut result = Vec::new();
    let mut current = data;
    
    while let Some(start) = current.find('(') {
        let end = find_matching_paren(current, start);
        if let Some(end_pos) = end {
            let point_str = &current[start+1..end_pos];
            let coords: Vec<&str> = point_str.split(',').map(|s| s.trim()).collect();
            
            if coords.len() == 2 {
                let x = Fq::from_str(coords[0]).unwrap();
                let y = Fq::from_str(coords[1]).unwrap();
                let point = G1Affine::new(x, y);
                // Validate point is on curve
                if point.is_on_curve() {
                    result.push(point);
                } else {
                    println!("Warning: Invalid point skipped");
                }
            }
            current = &current[end_pos+1..];
        } else {
            break;
        }
    }
    
    result
}

fn find_matching_paren(s: &str, start: usize) -> Option<usize> {
    let mut depth = 1;
    let mut pos = start + 1;
    let chars: Vec<char> = s.chars().collect();
    
    while pos < chars.len() && depth > 0 {
        if chars[pos] == '(' {
            depth += 1;
        } else if chars[pos] == ')' {
            depth -= 1;
        }
        pos += 1;
    }
    if depth == 0 {
        Some(pos - 1)
    } else {
        None
    }
}

fn parse_ta_response(response: &str) -> (Vec<Fr>, Fr, Vec<G1Affine>, Vec<G1Affine>, u64) {
    let parts: Vec<&str> = response.splitn(4, '#').collect();
    
    if parts.len() != 4 {
        panic!("Invalid response format - expected 4 parts separated by #, got {}", parts.len());
    }

    // Parse t(x) coefficients
    let tx_part = parts[0].strip_prefix("t(x):[")
        .unwrap_or_else(|| panic!("Invalid t(x) format"));
    let tx_part = tx_part.strip_suffix(']')
        .unwrap_or_else(|| panic!("Invalid t(x) format"));
    
    let tx_coeffs: Vec<Fr> = tx_part.split(',')
        .map(|s| Fr::from_str(s.trim()).unwrap())
        .collect();

    // Parse VPR
    let vpr_str = parts[1].strip_prefix("VPR:")
        .unwrap_or_else(|| panic!("Invalid VPR format"));
    let vpr = vpr_str.parse::<Fr>().unwrap();

    // Parse Proving Key
    let pk_part = parts[2].strip_prefix("PK:")
        .unwrap_or_else(|| panic!("Invalid PK format"));
    
    let pk_arrays: Vec<&str> = pk_part.splitn(2, "):(").collect();
    if pk_arrays.len() != 2 {
        panic!("Invalid PK format - could not split into g1 and g1_alpha parts");
    }
    
    let g1_s_powers_str = pk_arrays[0];
    let g1_alpha_powers_str = pk_arrays[1].strip_suffix(')')
        .unwrap_or_else(|| panic!("Invalid g1_alpha powers format"));
    
    // Parse G1 affine points
    let g1_s_powers = parse_g1_affine_points(g1_s_powers_str);
    let g1_alpha_powers = parse_g1_affine_points(g1_alpha_powers_str);

    let t2_str = parts[3].strip_prefix("T2:")
        .unwrap_or_else(|| panic!("Invalid T2 format"));
    let t2 = t2_str.parse::<u64>().unwrap();

    (tx_coeffs, vpr, g1_s_powers, g1_alpha_powers, t2)
}

fn append_to_excel(
    file_path: &str,
    vid: &str,
    pwd: &str,
    vpr: &str,
    g_p_s: &str,
    g_h_s: &str,
    g_alpha_p_s: &str,
    veh_comp_time: Duration,
    reg_latency: Duration,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    let bold = Format::new().set_bold();

    let mut row_count = 0;
    if Path::new(file_path).exists() {
        let mut existing_workbook: Xlsx<_> = open_workbook(file_path)?;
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
        worksheet.write_string_with_format(0, 0, "VID", &bold)?;
        worksheet.write_string_with_format(0, 1, "PWD", &bold)?;
        worksheet.write_string_with_format(0, 2, "VPR", &bold)?;
        worksheet.write_string_with_format(0, 3, "g^p(s)", &bold)?;
        worksheet.write_string_with_format(0, 4, "g^h(s)", &bold)?;
        worksheet.write_string_with_format(0, 5, "g^(alpha*p(s))", &bold)?;
        worksheet.write_string_with_format(0, 6, "Comp Time (ms)", &bold)?;
        worksheet.write_string_with_format(0, 7, "Reg Latency (ms)", &bold)?;
        row_count = 1;
    }
    let millis_format = Format::new().set_num_format("0.000");

    let new_row = row_count as u32;
    worksheet.write_string(new_row, 0, vid)?;
    worksheet.write_string(new_row, 1, pwd)?;
    worksheet.write_string(new_row, 2, vpr)?;
    worksheet.write_string(new_row, 3, g_p_s)?;
    worksheet.write_string(new_row, 4, g_h_s)?;
    worksheet.write_string(new_row, 5, g_alpha_p_s)?;
    worksheet.write_number_with_format(new_row, 6, veh_comp_time.as_millis() as f64/1000.0, &millis_format)?;
    worksheet.write_number_with_format(new_row, 7, reg_latency.as_millis() as f64/1000.0, &millis_format)?;

    workbook.save(file_path)?;
    println!("Data appended to {}", file_path);
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file_path = "veh_data.xlsx";
    let mut stream = TcpStream::connect("127.0.0.1:8080").expect("Failed to connect to TA");

    let start_latency = Instant::now();
    let start_comp1_time = Instant::now();

    let vid: String = rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(7)
        .map(char::from)
        .collect();
    let pwd: String = rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(5)
        .map(char::from)
        .collect();
    
    println!("Generated credentials:");
    println!("  VID: {}", vid);
    println!("  Password: {}", pwd);
    
    let r = Fr::rand(&mut rand::thread_rng());
    println!("  Random r: {}", r);
    
    let mut hasher = Sha256::new();
    hasher.update(format!("{}{}{}", vid, pwd, r));
    let vpr_bytes = hasher.finalize();
    let vpr = Fr::from_le_bytes_mod_order(&vpr_bytes);
    println!("  Computed VPR: {}", vpr);
    
    let t1 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let comp1_time = start_comp1_time.elapsed();
    
    // ===== EXCHANGE 1: Registration Request =====
    let request = format!("{},{},{},{}", vid, pwd, vpr, t1);
    stream.write_all(request.as_bytes()).expect("Failed to send request");
    
    // Read response from TA
    let mut len_buf = [0u8; 4];
    stream.read_exact(&mut len_buf).expect("Failed to read length");
    let msg_len = u32::from_be_bytes(len_buf) as usize;

    let mut buffer = vec![0u8; msg_len];
    stream.read_exact(&mut buffer).expect("Failed to read message");
    let response = String::from_utf8(buffer).expect("Invalid UTF-8");
    
    println!("\n=== EXCHANGE 1 COMPLETE ===");
    println!("Response length: {}", response.len());
    
    // Parse TA response
    let start_comp2_time = Instant::now();
    let (tx_coeffs, received_vpr, g1_s_points, g1_alpha_points, t2) = parse_ta_response(&response);
    
    println!("Parsed {} G1 points, {} G1 alpha points", g1_s_points.len(), g1_alpha_points.len());
    
    let tc = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    
    const THRESHOLD_TIME: u64 = 4;
    
    if received_vpr == vpr && (tc - t2) < THRESHOLD_TIME {
        println!("Both conditions satisfied - VPRs match and timestamp is valid");
        
        // ===== EXCHANGE 2: Vehicle Computes Commitments =====
        let degree_h = rand::thread_rng().gen_range(5..=10);
        let h_x: Vec<Fr> = (0..=degree_h).map(|_| Fr::rand(&mut rand::thread_rng())).collect();
        
        // Compute p(x) = h(x) * t(x)
        let p_x: Vec<Fr> = {
            let mut p = vec![Fr::zero(); h_x.len() + tx_coeffs.len() - 1];
            for (i, &h_coeff) in h_x.iter().enumerate() {
                for (j, &t_coeff) in tx_coeffs.iter().enumerate() {
                    p[i + j] += h_coeff * t_coeff;
                }
            }
            p
        };
        
        println!("p_x length: {}, g1_s_points length: {}", p_x.len(), g1_s_points.len());
        
        // Compute commitments using MSM - ensure we don't exceed bounds
        let g_p_s = G1Projective::msm_unchecked(
            &g1_s_points[..std::cmp::min(p_x.len(), g1_s_points.len())], 
            &p_x[..std::cmp::min(p_x.len(), g1_s_points.len())]
        );
        let g_h_s = G1Projective::msm_unchecked(
            &g1_s_points[..std::cmp::min(h_x.len(), g1_s_points.len())], 
            &h_x[..std::cmp::min(h_x.len(), g1_s_points.len())]
        );
        let g_alpha_p_s = G1Projective::msm_unchecked(
            &g1_alpha_points[..std::cmp::min(p_x.len(), g1_alpha_points.len())], 
            &p_x[..std::cmp::min(p_x.len(), g1_alpha_points.len())]
        );
        
        let comp2_time = start_comp2_time.elapsed();
        
        println!("Storing commitments locally:");
        println!("  g^p(s) computed");
        println!("  g^h(s) computed");
        println!("  g^αp(s) computed");
        
        // ===== EXCHANGE 3: Send g^p(s) to TA =====
        let t3 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let g_p_str = format!("G_P:({},{},{}),{}", g_p_s.x, g_p_s.y, g_p_s.z, t3);
        println!("[VEH] Sending g^p(s)");
        
        stream.write_all(g_p_str.as_bytes()).expect("Failed to send g^p(s)");
        stream.flush().expect("Failed to flush stream");
        
        // Read ACK from TA
        let mut ack_len_buf = [0u8; 4];
        match stream.read_exact(&mut ack_len_buf) {
            Ok(_) => {
                let ack_len = u32::from_be_bytes(ack_len_buf) as usize;
                println!("[VEH] ACK length: {}", ack_len);
                
                let mut ack_buffer = vec![0u8; ack_len];
                stream.read_exact(&mut ack_buffer).expect("Failed to read ACK");
                let ack_response = String::from_utf8(ack_buffer).expect("Invalid ACK UTF-8");
                
                println!("\n=== EXCHANGE 3 COMPLETE ===");
                println!("TA ACK: {}", ack_response);
            }
            Err(e) => {
                println!("[VEH] Failed to read ACK: {}", e);
                println!("[VEH] Continuing with registration...");
            }
        }
        
        let reg_latency = start_latency.elapsed();
        let veh_comp_time = comp1_time + comp2_time;
        
        println!("\n=== REGISTRATION COMPLETE ===");
        println!("Vehicle Computation Time: {:?} ms", veh_comp_time.as_millis());
        println!("Registration Latency: {:?} ms", reg_latency.as_millis());
        
        // Store in Excel
        append_to_excel(
            file_path,
            &vid,
            &pwd,
            &vpr.to_string(),
            &format!("({},{},{})", g_p_s.x, g_p_s.y, g_p_s.z),
            &format!("({},{},{})", g_h_s.x, g_h_s.y, g_h_s.z),
            &format!("({},{},{})", g_alpha_p_s.x, g_alpha_p_s.y, g_alpha_p_s.z),
            veh_comp_time,
            reg_latency,
        )?;

        println!("Data stored successfully in {}", file_path);
    } else {
        println!("Conditions not satisfied - registration failed");
        if received_vpr != vpr {
            println!("VPR mismatch");
        }
        if (tc - t2) >= THRESHOLD_TIME {
            println!("Timestamp threshold exceeded ({} seconds)", tc - t2);
        }
    }
    Ok(())
}