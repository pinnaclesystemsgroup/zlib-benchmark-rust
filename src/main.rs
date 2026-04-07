use flate2::Compression;
use flate2::write::ZlibEncoder;
use std::io::Write;

fn main() {
    println!("Flate2 (zlib) crate version: {}", env!("CARGO_PKG_VERSION"));

    let sizes: Vec<usize> = vec![16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384];

    println!("\nBenchmark: repetitive text payload");
    println!("-------------------------------------------------------------");
    println!("{:<9}{:<15}{:<11}Status", "Size(B)", "Compressed(B)", "Ratio");
    println!("-------------------------------------------------------------");

    let mut first_winning_size: Option<usize> = None;
    let pattern = "Hello from zlib! ";

    for size in &sizes {
        let mut input = String::with_capacity(*size);
        while input.len() < *size {
            input.push_str(pattern);
        }
        input.truncate(*size);

        let src_size = input.len();

        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        match encoder.write_all(input.as_bytes()) {
            Ok(()) => {}
            Err(e) => {
                println!("{:<9}{:<15}{:<11}compress error: {}", src_size, "error", "-", e);
                continue;
            }
        }

        let compressed = match encoder.finish() {
            Ok(data) => data,
            Err(e) => {
                println!("{:<9}{:<15}{:<11}finish error: {}", src_size, "error", "-", e);
                continue;
            }
        };

        let compressed_size = compressed.len();
        let ratio = compressed_size as f64 / src_size as f64;
        let winning = compressed_size < src_size;

        if winning && first_winning_size.is_none() {
            first_winning_size = Some(*size);
        }

        let status = if winning { "smaller" } else { "larger" };
        println!("{:<9}{:<15}{:.3}      {}", src_size, compressed_size, ratio, status);
    }

    println!("-------------------------------------------------------------");
    match first_winning_size {
        Some(size) => println!("Compression first wins at size: {} bytes", size),
        None => println!("Compression did not win for tested sizes."),
    }
}
