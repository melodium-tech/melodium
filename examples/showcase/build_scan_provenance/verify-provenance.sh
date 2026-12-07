#!/bin/sh
# Verifies the provenance api.melodium.tech signed for a run, with the key it publishes, then
# tells which files given after the run id it covers.
#
#   ./verify-provenance.sh <run id> [file...]
#
# Needs curl, Python 3 and OpenSSL 3, and MELODIUM_API_TOKEN to read the run's artifacts.
# MELODIUM_API_URL defaults to https://api.melodium.tech/0.1.
set -eu

if [ $# -lt 1 ]; then
    echo "usage: $0 <run id> [file...]" >&2
    exit 2
fi
run="$1"
shift
api="${MELODIUM_API_URL:-https://api.melodium.tech/0.1}"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The statement, signed by api.melodium.tech once the run is over, and every key it signs with.
curl -fsS -H "Authorization: Bearer ${MELODIUM_API_TOKEN:?MELODIUM_API_TOKEN is not set}" \
    "$api/artifacts/$run/provenance" -o "$work/provenance.intoto.jsonl"
curl -fsS "$api/provenance/keys" -o "$work/keys.json"

# What was signed (DSSE's pre-authentication encoding), the signature, the statement, and the
# public key the signature names.
python3 - "$work" <<'EOF'
import base64, json, sys

work = sys.argv[1]
with open(f"{work}/provenance.intoto.jsonl") as lines:
    envelope = json.loads(lines.readline())
payload_type = envelope["payloadType"].encode()
payload = base64.b64decode(envelope["payload"])
signature = envelope["signatures"][0]
with open(f"{work}/keys.json") as keys:
    key = next(
        (key for key in json.load(keys)["keys"] if key["key_id"] == signature["keyid"]), None
    )
if key is None:
    sys.exit(f"no published key named {signature['keyid']}")
with open(f"{work}/pae.bin", "wb") as pae:
    pae.write(b"DSSEv1 %d %s %d %s" % (len(payload_type), payload_type, len(payload), payload))
with open(f"{work}/sig.bin", "wb") as sig:
    sig.write(base64.b64decode(signature["sig"]))
with open(f"{work}/statement.json", "wb") as statement:
    statement.write(payload)
with open(f"{work}/key.pem", "w") as pem:
    pem.write(key["public_key_pem"])
print(f"signed with {signature['keyid']}")
EOF

# Fails, and stops here, for anything changed since api.melodium.tech signed it.
openssl pkeyutl -verify -pubin -inkey "$work/key.pem" -rawin -in "$work/pae.bin" \
    -sigfile "$work/sig.bin"

# What the statement covers, and whether each file given is one of its subjects.
python3 - "$work/statement.json" "$@" <<'EOF'
import hashlib, json, sys

with open(sys.argv[1]) as statement:
    statement = json.load(statement)
parameters = statement["predicate"]["buildDefinition"]["externalParameters"]
print(f"run {statement['predicate']['runDetails']['metadata']['invocationId']}")
print(f"source {json.dumps(parameters.get('source'))}")
subjects = {}
for subject in statement["subject"]:
    evidence = (subject.get("annotations") or {}).get("evidence")
    subjects[subject["digest"]["sha256"]] = subject["name"]
    print(f"  {subject['digest']['sha256']}  {subject['name']}" + (f" ({evidence} evidence)" if evidence else ""))

missing = False
for path in sys.argv[2:]:
    with open(path, "rb") as file:
        digest = hashlib.sha256(file.read()).hexdigest()
    if digest in subjects:
        print(f"{path}: {subjects[digest]}")
    else:
        print(f"{path}: not covered by this statement")
        missing = True
sys.exit(1 if missing else 0)
EOF
