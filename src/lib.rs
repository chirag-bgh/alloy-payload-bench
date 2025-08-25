use alloy_primitives::{Address, B256, FixedBytes, U256};
use alloy_rpc_types_engine::{BlobsBundleV1, ExecutionPayloadV3};
use flate2::read::GzDecoder;
use ssz_derive::{Decode, Encode};
use std::io::Read;

pub type BlsSignature = FixedBytes<96>;

#[derive(Debug, Clone, Encode, Decode)]
pub struct BidTrace {
    pub slot: u64,
    pub parent_hash: B256,
    pub block_hash: B256,
    pub builder_pubkey: FixedBytes<48>,
    pub proposer_pubkey: FixedBytes<48>,
    pub proposer_fee_recipient: Address,
    pub gas_limit: u64,
    pub gas_used: u64,
    pub value: U256,
}

#[derive(Debug, Clone, Encode, Decode)]
pub struct SignedBidSubmissionDenebAlloy {
    pub message: BidTrace,
    pub execution_payload: ExecutionPayloadV3,
    pub blobs_bundle: BlobsBundleV1,
    pub signature: BlsSignature,
}

pub fn decompress_gzip(compressed_data: &[u8]) -> Vec<u8> {
    let mut decoder = GzDecoder::new(compressed_data);
    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed).unwrap();
    decompressed
}
