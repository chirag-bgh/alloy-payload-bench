use alloy_payload_bench::{SignedBidSubmissionDenebAlloy, decompress_gzip};
use criterion::{BenchmarkId, Criterion, black_box, criterion_group, criterion_main};
use ssz::Decode;

pub fn benchmark_ssz_decode_with_real_data(c: &mut Criterion) {
    let req_payload_bytes_ssz_gz =
        include_bytes!("../test_data/submitBlockPayloadDeneb_Goerli.ssz.gz");
    let ssz_bytes = decompress_gzip(req_payload_bytes_ssz_gz);

    println!(
        "SSZ size: {} bytes ({:.2} MB)",
        ssz_bytes.len(),
        ssz_bytes.len() as f64 / 1024.0 / 1024.0
    );

    let mut group = c.benchmark_group("payload_decoding");

    group.bench_with_input(
        BenchmarkId::new("ethereum_ssz with alloy types", "deneb_payload"),
        &ssz_bytes.as_slice(),
        |b, payload| {
            b.iter(|| {
                let submission =
                    black_box(SignedBidSubmissionDenebAlloy::from_ssz_bytes(payload).unwrap());
                black_box(submission)
            });
        },
    );

    group.finish();
}

criterion_group!(benches, benchmark_ssz_decode_with_real_data,);
criterion_main!(benches);
