# TreadProof — InstaWard #2 Technical Proof of Concept

## Overview

This repository package documents the technical feasibility
of a new Soroban-based mass comparison commitment system
for TreadProof.

Proof of concept date: December 4, 2026.
Network: Stellar Testnet.
Status: Experimental prototype, not a production release.

## Objective

Demonstrate that four reported mass measurements from an
existing TireRegistry batch can be converted into a canonical
summary, hashed using SHA-256, anchored in a separate Soroban
contract, and independently verified.

## Verified results

- Two experimental contract versions compiled successfully.
- V1 automated tests: 3/3 passed.
- V2 automated tests: 6/6 passed.
- Three experimental contract instances deployed.
- Eight selected transactions confirmed and archived.
- Independent comparison against TireRegistry.
- Tampered summary detection.
- Duplicate commitment rejection.
- Storage TTL inspection and extension.
- Successful Freighter signing through Stellar Lab.

## Existing TireRegistry

Contract:
CABWQG36C7ZNGREQUJBZOMSWG4T3KVR2RH2OGRLUM2GMTCBYWOEV6KYS

Synthetic batch: 4

| Measurement | Mass in grams |
|---|---:|
| Declared | 5000000 |
| Pickup | 4980000 |
| Received | 4950000 |
| Valorized | 4900000 |

Canonical summary SHA-256:

016d5feaec2753f72f144cae943f572bbc45720ff89f0e6ab8a9a6ccf890acc7

## Experimental contracts

### V1

CDXGSNLBKT5232G25WUOSLD5WEWUT57AORCAE2L67AOZJXLMDJGUAHJU

### V2 — CLI authorization

CCRJ3BVDCNHEDQ7VLY6A52NFK4VKG433E4TPSGXVQPV2XFRFA7Y6MF6W

Confirmed batch commitment ledger: 6081210.

### V2 — Freighter authorization

CAVGBPKFBZKKHBM4LHOM3MSWQTY5JXHV6RCGBNNOOIMDYGN2ZLQYUJ6R

Confirmed Freighter transaction:

https://stellar.expert/explorer/testnet/tx/9de2402e5530a7b79f0d2bd8445b49b917b200c4e61c4cd4988e0071daee6009

Ledger: 6081411.

## Reproduction

Tested environment:

- Rust 1.98.1
- Cargo 1.98.1
- Soroban SDK 28.0.0
- Stellar CLI 30.0.1
- wasm32v1-none target
- Ubuntu WSL
- Python 3 and curl

Run from the package root:

    cd contracts/v1
    cargo +1.98.1 test --locked --lib

    cd ../v2
    cargo +1.98.1 test --locked --lib

The verification scripts are located in scripts/.

verify_batch4.py compares the existing TireRegistry
measurements against the V2 commitment.

The script expects a locally configured Testnet identity
named treadproof-poc2. Independent reviewers can use their
own funded Testnet identity by changing the local account
alias in the script. No original private key is required.

verify_ttl.py inspects the Wasm, contract instance,
and persistent batch record TTL.

Live verification depends on Testnet and RPC availability.
Archived RPC responses are historical evidence, not proof
of current network availability.

## Evidence integrity

Run from the package root:

    sha256sum -c SHA256SUMS.txt

The evidence directory includes archived RPC responses,
automated test results, mass verification results,
TTL observations, and toolchain versions.

## Limitations

- All demonstrated batches are synthetic.
- The contract does not independently verify physical
  recycling or legal compliance.
- The V2 contract does not internally query TireRegistry
  to validate mass measurements.
- Cross-contract comparison is performed externally.
- Freighter signing was demonstrated through Stellar Lab,
  not through the TreadProof web application.
- Testnet resets and storage expiration remain dependencies.
- TTL extension was tested on the CLI-authorized V2 instance.

## Relationship to the second InstaWard

This proof of concept establishes technical feasibility
before funding.

The proposed second InstaWard will focus on new work beyond
this prototype, including its definitive integration into
TreadProof, application-level wallet interaction,
verification interfaces, error handling, documentation,
and reproducible final acceptance testing.

The completed experimental work is not presented as
future funded development.

