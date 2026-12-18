//! Baseline scanner throughput on a synthetic in-memory image.
//!
//! The benchmark measures signature search and source reads for an unaligned
//! raw stream and a sector-aligned (512-byte) device stream. It is a smoke
//! regression check, not a substitute for measuring real drives or filesystems.

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use reclaim::{SourceReader, scan_reader};
use std::{hint::black_box, io::Cursor, sync::atomic::AtomicBool};

const IMAGE_BYTES: usize = 4 * 1024 * 1024;

fn synthetic_image() -> Vec<u8> {
    let mut data = vec![0_u8; IMAGE_BYTES];
    for (index, byte) in data.iter_mut().enumerate() {
        // Deterministic byte mix that avoids long zero runs and long repeated
        // signatures; the scanner still performs a full window pass on it.
        let mixed = index.wrapping_mul(31).wrapping_add(index / 7);
        *byte = u8::try_from(mixed % 251).unwrap_or(0);
    }
    data
}

fn scan_once(image: &[u8], alignment: usize) {
    let size = u64::try_from(image.len()).unwrap_or(u64::MAX);
    let cancel = AtomicBool::new(false);
    if let Ok(mut source) = SourceReader::new(Cursor::new(image), alignment, Some(size)) {
        let result = black_box(scan_reader(&mut source, black_box(&cancel), |_| {}));
        black_box(result.is_ok());
    }
}

fn scanner_throughput(c: &mut Criterion) {
    let image = synthetic_image();
    let bytes = u64::try_from(image.len()).unwrap_or(u64::MAX);
    let mut group = c.benchmark_group("scanner");
    group.sample_size(10);
    group.throughput(Throughput::Bytes(bytes));
    group.bench_function("raw_stream_4mib", |b| {
        b.iter(|| scan_once(&image, 1));
    });
    group.bench_function("sector_aligned_512_4mib", |b| {
        b.iter(|| scan_once(&image, 512));
    });
    group.finish();
}

criterion_group!(benches, scanner_throughput);
criterion_main!(benches);
