### Basic Usage

```bash
cargo bench
```

## Benchmark Results

### Latest Performance Metrics

**Test Environment:**
- **Payload Type:** SignedBidSubmissionDenebAlloy (Deneb)
- **Data Source:** Real Ethereum payload data (gzipped SSZ)
- **Payload Size:** 872,081 bytes (0.83 MB)

**SSZ Decoding Performance:**
```
payload_decoding/ethereum_ssz with alloy types/deneb_payload
                        time:   [60.030 µs 60.572 µs 61.327 µs]
                        change: [-4.3685% -2.5145% -0.7576%] (p = 0.01 < 0.05)
                        Change within noise threshold.
Found 12 outliers among 100 measurements (12.00%)
  6 (6.00%) high mild
  6 (6.00%) high severe
```