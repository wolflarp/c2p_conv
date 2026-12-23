use flate2::{FlushCompress, Status};

use crate::enums::CompressionLevel;

pub fn to_rgb565(rgb32: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = vec![];

    for slice in rgb32.chunks_exact(3) {
        let mut pixel: u16 = 0;

        let r5 = (slice[0] >> 3 & 0b0001_1111) as u16;
        let g6 = (slice[1] >> 2 & 0b0011_1111) as u16;
        let b5 = (slice[2] >> 3 & 0b0001_1111) as u16;

        pixel |= (r5 << 11) | (g6 << 5) | (b5);

        out.extend_from_slice(&mut pixel.to_be_bytes());
    }

    out
}

pub fn compress(rgb565: &[u8], level: CompressionLevel) -> Vec<u8> {
    let mut buf: Vec<u8> = Vec::with_capacity(rgb565.len() + rgb565.len() / 8); // ...glup
    
    let status = flate2::Compress::new(level.into(), true).compress_vec(rgb565, &mut buf, FlushCompress::Finish)
        .expect("compression failed");

    assert_eq!(status, Status::StreamEnd, "compression failed: stream cut off");

    println!("compressed {}b to {}b", rgb565.len(), buf.len());

    buf
}