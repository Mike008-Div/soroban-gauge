# Metrics

Each scenario reports the resources the Soroban host metered for the measured
call (soroban-env-host's `InvocationResources`) and a fee estimate for them.

| Metric | Affects fee | Meaning |
|---|---|---|
| `instructions` | yes | Modelled CPU instructions. The main measure of compute. Mainnet limit per transaction: 400,000,000. |
| `mem_bytes` | no | Modelled memory. Not charged, but capped (41,943,040 bytes per transaction on mainnet). |
| `disk_read_entries` | yes | Ledger entries read from disk (archived/restored Soroban entries and classic entries). Usually 0 in this host. |
| `memory_read_entries` | no | Live (in-memory) Soroban entries the call accessed. Added to `disk_read_entries` in the table's "entries read" column; only the disk part is charged. |
| `write_entries` | yes | Ledger entries written. |
| `disk_read_bytes` | yes | Bytes read from disk. |
| `write_bytes` | yes | Bytes written to the ledger. Growth here usually means a new or bigger storage entry. |
| `contract_events_size_bytes` | yes | Total size of emitted events. |
| `persistent_rent_ledger_bytes` | yes (rent) | Rent extension of persistent entries, in ledger-bytes (bytes × ledgers). |
| `persistent_entry_rent_bumps` | yes (rent) | Persistent entries whose TTL was extended. |
| `temporary_rent_ledger_bytes` | yes (rent) | As above, for temporary entries. |
| `temporary_entry_rent_bumps` | yes (rent) | As above, for temporary entries. |
| `fee_total` | — | Estimated resource fee in stroops (1 XLM = 10,000,000 stroops). |

The fee breakdown in the JSON report (`fee.instructions`, `fee.write_bytes`,
...) shows which resource the fee comes from. For small contracts, rent
usually dominates and instructions are a rounding error. In the example
counter, `increment: first call creates the entry` pays about 660,000 stroops
of persistent rent for the new counter entry (extended to 30 days). The
existing-entry call pays none, because the TTL is already long enough. Both
pay about 2.19 million stroops of temporary rent for the auth nonce entry that
`require_auth` writes. The instruction fee for either is under 250 stroops.
That is why instructions and fees are compared separately.
