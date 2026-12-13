use std::{
    net::{TcpListener, TcpStream},
    io::{Read, Write},
    thread,
    time::Duration,
};
use clap::Parser; 
use anyhow::Result;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// RSU ID (1 or 2)
    #[arg(short, long)]
    rsu_id: u8,

    /// SDNC IP address
    #[arg(short, long, default_value = "127.0.0.1")] // 127.0.0.1 10.61.5.154
    sdnc_ip: String,
}

fn handle_client(mut client_stream: TcpStream, sdnc_addr: &str, rsu_id: u8) -> Result<()> {
    // Configure streams
    client_stream.set_nodelay(true)?;
    client_stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    client_stream.set_write_timeout(Some(Duration::from_secs(5)))?;

    println!("[RSU{}] New connection from Platoon Head", rsu_id);

    // 1. Read length-prefixed proof
    let mut len_buf = [0u8; 4];
    client_stream.read_exact(&mut len_buf)?;
    let proof_len = u32::from_be_bytes(len_buf) as usize;
    
    let mut proof_data = vec![0u8; proof_len];
    client_stream.read_exact(&mut proof_data)?;
    println!("[RSU{}] Received {} byte proof from Platoon Head", rsu_id, proof_len);

    // 2. Forward to SDNC
    println!("[RSU{}] Forwarding to SDNC at {}...", rsu_id, sdnc_addr);
    let mut sdnc_stream = connect_to_sdnc(sdnc_addr, 3)?;
    
    // Send length prefix first
    sdnc_stream.write_all(&(proof_len as u32).to_be_bytes())?;
    // Send proof data
    sdnc_stream.write_all(&proof_data)?;
    sdnc_stream.flush()?;
    println!("[RSU{}] Proof forwarded to SDNC", rsu_id);

    // 3. Get SDNC response
    let mut status_buf = [0u8; 4]; // "PASS" or "FAIL"
    sdnc_stream.read_exact(&mut status_buf)?;
    let status = std::str::from_utf8(&status_buf)?;
    println!("[RSU{}] Received status from SDNC: {}", rsu_id, status);

    // 4. Forward response back to Platoon Head
    client_stream.write_all(&status_buf)?; // Fixed: Added & before status_buf
    client_stream.flush()?;
    println!("[RSU{}] Status forwarded to Platoon Head", rsu_id);

    Ok(())
}

fn connect_to_sdnc(sdnc_addr: &str, max_retries: u32) -> Result<TcpStream> {
    let mut retries = 0;
    loop {
        match TcpStream::connect(sdnc_addr) {
            Ok(stream) => {
                println!("Successfully connected to SDNC");
                return Ok(stream);
            }
            Err(e) if retries < max_retries => {
                retries += 1;
                eprintln!("Connection attempt {} failed: {}. Retrying...", retries, e);
                thread::sleep(Duration::from_secs(1));
            }
            Err(e) => return Err(e.into()),
        }
    }
}

fn main() -> Result<()> {
    let args = Args::parse();
    let rsu_port = 8000 + args.rsu_id as u16;
    let sdnc_addr = format!("{}:9000", args.sdnc_ip); // Taken from Cmd line args

    let listener = TcpListener::bind(format!("127.0.0.1:{}", rsu_port))?; // 10.0.0.100 127.0.0.1
    println!("[RSU{}] Forwarder listening on port {}", args.rsu_id, rsu_port);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("[RSU{}] New connection from {:?}", args.rsu_id, stream.peer_addr());
                
                let sdnc_addr = sdnc_addr.clone();
                let rsu_id = args.rsu_id;
                
                thread::spawn(move || {
                    if let Err(e) = handle_client(stream, &sdnc_addr, rsu_id) {
                        eprintln!("[RSU{}] Error handling connection: {}", rsu_id, e);
                    }
                });
            }
            Err(e) => eprintln!("[RSU{}] Connection failed: {}", args.rsu_id, e),
        }
    }

    Ok(())
}