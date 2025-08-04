use serde::Deserialize;
use sgx_isa::{Report, Targetinfo};
use std::io::Write;
use std::net::TcpStream;

#[derive(Debug, Deserialize)]
struct Target {
    target_info: Vec<u8>,
}

#[derive(Debug, Deserialize)]
struct Quote {
    quote: Vec<u8>,
}

fn main() {
    let result = fetch_target_info("127.0.0.1:8082").unwrap();

    let target_info = Targetinfo::try_copy_from(&result).unwrap();
    println!("report: {:?}", Report::for_target(&target_info, &[0u8; 64]));
    let result = fetch_quote(
        "127.0.0.1:8082",
        &Report::for_target(&target_info, &[0u8; 64]),
    );
    match result {
        Ok(quote) => {
            println!("Quote: {:?}", quote);
        }
        Err(e) => {
            eprintln!("Error fetching quote: {}", e);
            std::process::exit(1);
        }
    }
}

fn fetch_target_info(server_addr: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect(server_addr)?;

    let request = format!(
        "GET /targetinfo HTTP/1.1\r\n\
         Host: {}\r\n\
         Connection: close\r\n\
         User-Agent: sgx-client/1.0\r\n\
         Accept: application/json\r\n\
         \r\n",
        server_addr
    );

    stream.write_all(request.as_bytes())?;

    let mut response = Vec::new();
    std::io::copy(&mut stream, &mut response)?;

    let response_str = String::from_utf8(response)?;

    let body = parse_http_response(&response_str)?;

    let target: Target = serde_json::from_str(&body).unwrap();
    let target_info = target.target_info;

    Ok(target_info)
}

fn fetch_quote(server_addr: &str, report: &Report) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect(server_addr)?;

    let report_bytes: &[u8] = report.as_ref();
    println!("{:?}", Report::try_copy_from(report_bytes).unwrap());

    let report_json = serde_json::json!({
        "report": report_bytes,
    });

    let request = format!(
        "POST /quote HTTP/1.1\r\n\
       Host: {}\r\n\
       Content-Type: application/json\r\n\
       Content-Length: {}\r\n\
       Connection: close\r\n\r\n{}",
        server_addr,
        report_json.to_string().len(),
        report_json.to_string()
    );

    stream.write_all(request.as_bytes())?;

    let mut response = Vec::new();
    std::io::copy(&mut stream, &mut response)?;

    let response_str = String::from_utf8(response)?;

    let body = parse_http_response(&response_str)?;

    let quote: Quote = serde_json::from_str(&body)?;

    Ok(quote.quote)
}

fn parse_http_response(response: &str) -> Result<String, Box<dyn std::error::Error>> {
    let body_start = response
        .find("\r\n\r\n")
        .ok_or("Invalid HTTP response: no body separator found")?
        + 4;

    let body = &response[body_start..];
    Ok(body.to_string())
}
