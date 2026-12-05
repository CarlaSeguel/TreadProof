import base64
import struct
import json
import urllib.request

RPC = "https://soroban-testnet.stellar.org"

ANCHOR = "CCRJ3BVDCNHEDQ7VLY6A52NFK4VKG433E4TPSGXVQPV2XFRFA7Y6MF6W"
REGISTRY = "CABWQG36C7ZNGREQUJBZOMSWG4T3KVR2RH2OGRLUM2GMTCBYWOEV6KYS"

WASM_HASH = "9d00cb402ae011c9b20f7672cc99b4f89288f96790c038bfaedc14ff0f5a3438"

def u32(value):
    return struct.pack(">I", value)

def contract_address(address):
    raw = base64.b32decode(address)
    assert len(raw) == 35
    assert raw[0] == 16
    return u32(1) + raw[1:33]

def encode(data):
    return base64.b64encode(data).decode()

def symbol(value):
    raw = value.encode()
    padding = b"\x00" * ((-len(raw)) % 4)
    return u32(15) + u32(len(raw)) + raw + padding

def ledger_key(scval):
    return encode(
        u32(6)
        + contract_address(ANCHOR)
        + scval
        + u32(1)
    )

record_key = (
    u32(16)
    + u32(1)
    + u32(3)
    + symbol("Record")
    + u32(18)
    + contract_address(REGISTRY)
    + u32(5)
    + struct.pack(">Q", 4)
)

keys = {
    "WASM": encode(u32(7) + bytes.fromhex(WASM_HASH)),
    "INSTANCE": ledger_key(u32(20)),
    "BATCH_4": ledger_key(record_key)
}

payload = {
    "jsonrpc": "2.0",
    "id": 1,
    "method": "getLedgerEntries",
    "params": {
        "keys": list(keys.values())
    }
}

request = urllib.request.Request(
    RPC,
    data=json.dumps(payload).encode(),
    headers={"Content-Type": "application/json"}
)

import subprocess

response = subprocess.run(
    [
        "curl", "-sS", "--fail-with-body",
        "--max-time", "30",
        "-H", "Content-Type: application/json",
        "--data-binary", "@-",
        RPC
    ],
    input=request.data,
    capture_output=True
)

if response.returncode != 0:
    print(response.stderr.decode())
    print(response.stdout.decode())
    raise RuntimeError("RPC request failed")

data = json.loads(response.stdout)

if "error" in data:
    raise RuntimeError(data["error"])

result = data["result"]
latest = result["latestLedger"]

print("Ledger actual:", latest)

entries = {
    entry["key"]: entry
    for entry in result.get("entries", [])
}

all_active = True

for name, key in keys.items():
    print("\n===", name, "===")

    entry = entries.get(key)

    if entry is None:
        print("Entrada no encontrada")
        all_active = False
        continue

    ttl = entry.get("liveUntilLedgerSeq")

    if ttl is None:
        print("TTL no disponible")
        all_active = False
        continue

    remaining = ttl - latest

    print("Activo hasta ledger:", ttl)
    print("Ledgers restantes:", remaining)
    print("Dias aproximados:", round(remaining * 5 / 86400, 2))

    if remaining <= 0:
        all_active = False

print()

if all_active:
    print("MASS_COMPARISON_TTL_READ_PASS")
else:
    print("MASS_COMPARISON_TTL_REVIEW_REQUIRED")
