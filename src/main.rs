use std::env;

use base62_rust::base62::*;

fn hex_to_bytes(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect::<Vec<_>>()
        .join("")
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!(
            "Usage:
base62_rust encode <number>
base62_rust decode <string>
base62_rust encodebytes <hex>
base62_rust decodebytes <base62>"
        );
        return;
    }

    match args[1].as_str() {
        "encode" => {
            let n: u128 = args[2].parse().unwrap();
            println!("{}", encode_default(n));
        }

        "decode" => {
            println!("{}", decode_default(&args[2]).unwrap());
        }

        "encodebytes" => {
            let bytes = hex_to_bytes(&args[2]);
            println!("{}", encode_bytes_default(&bytes));
        }

        "decodebytes" => {
            let bytes = decode_bytes_default(&args[2]).unwrap();
            println!("{}", bytes_to_hex(&bytes));
        }

        _ => {
            eprintln!("Unknown command");
        }
    }
}