use std::io::{Read, Write};
use std::net::TcpStream;

// Can't wait for this to not work on Day 2
//
// Holy fuck it doesn't even work on day 1, imma do TLS later
pub fn get_input(day: u8) -> std::io::Result<String> {
    let path = format!("GET /2026/day/{day}/input HTTP/1.1");
    let mut stream = TcpStream::connect("adventofcode.com:80")?;
    
    let request = format!("{path}\r\nHost: adventofcode.com\r\nConnection: close\r\n\r\n");

    stream.write_all(request.as_bytes())?;

    let mut response = String::new();
    stream.read_to_string(&mut response)?;

    println!("{}", response);
    Ok(response)
}