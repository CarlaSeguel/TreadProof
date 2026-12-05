import json
import hashlib
import subprocess

REGISTRY = "CABWQG36C7ZNGREQUJBZOMSWG4T3KVR2RH2OGRLUM2GMTCBYWOEV6KYS"
ANCHOR = "CCRJ3BVDCNHEDQ7VLY6A52NFK4VKG433E4TPSGXVQPV2XFRFA7Y6MF6W"
SIGNER = "GA4T522ZREOGCPOA5SRAUZJGBEOCXAD35SNAVPD252ZJ2DJLTOMEFJ6A"
BATCH_ID = 4

def invoke(contract, args):
    cmd = [
        "stellar", "contract", "invoke",
        "--id", contract,
        "--source-account", "treadproof-poc2",
        "--network", "testnet",
        "--send", "no",
        "--"
    ] + args

    result = subprocess.run(
        cmd,
        capture_output=True,
        text=True,
        check=True
    )

    return json.loads(result.stdout)

def digest(data):
    canonical = json.dumps(
        data,
        separators=(",", ":"),
        ensure_ascii=False
    )
    return hashlib.sha256(
        canonical.encode("utf-8")
    ).hexdigest()

print("=== CONSULTANDO TIREREGISTRY ===")

batch = invoke(
    REGISTRY,
    ["get_batch", "--id", str(BATCH_ID)]
)

assert batch["id"] == BATCH_ID
assert batch["status"] == "Valorized"

summary = {
    "version": "mass-comparison-v2",
    "network": "Test SDF Network ; September 2015",
    "registry_contract": REGISTRY,
    "batch_id": str(BATCH_ID),
    "declared_g": str(batch["declared_mass"]),
    "pickup_g": str(batch["pickup_mass"]),
    "received_g": str(batch["received_mass"]),
    "valorized_g": str(batch["valorized_mass"])
}

local_hash = digest(summary)

print("Estado:", batch["status"])
print("Masa declarada:", summary["declared_g"])
print("Masa retiro:", summary["pickup_g"])
print("Masa recibida:", summary["received_g"])
print("Masa valorizada:", summary["valorized_g"])
print("Hash calculado:", local_hash)

print("\n=== CONSULTANDO MASSCOMPARISONANCHOR V2 ===")

record = invoke(
    ANCHOR,
    [
        "get",
        "--registry", REGISTRY,
        "--batch_id", str(BATCH_ID)
    ]
)

assert record is not None
assert record["registry"] == REGISTRY
assert record["batch_id"] == BATCH_ID
assert record["signer"] == SIGNER

print("Hash on-chain:", record["hash"])

assert record["hash"] == local_hash

print("\nMASS_COMPARISON_ONCHAIN_MATCH_PASS")

print("\n=== PRUEBA DE MODIFICACION ===")

modified = summary.copy()
modified["received_g"] = str(
    int(summary["received_g"]) - 10000
)

modified_hash = digest(modified)

print("Hash modificado:", modified_hash)

assert modified_hash != record["hash"]

print("MASS_COMPARISON_TAMPER_DETECTION_PASS")

print("\nMASS_COMPARISON_BATCH4_VERIFICATION_PASS")
