import random
import subprocess
import sys

import base62

# Path to the compiled Rust executable
RUST_EXE = r"rust-port\target\release\base62_rust.exe"


def rust(*args):
    """Run the Rust executable and return stdout."""
    result = subprocess.run(
        [RUST_EXE, *args],
        capture_output=True,
        text=True,
    )

    if result.returncode != 0:
        print(result.stderr)
        sys.exit(1)

    return result.stdout.strip()


def random_bytes():
    """Generate a random byte array (0–100 bytes)."""
    return bytes(random.getrandbits(8) for _ in range(random.randint(0, 100)))


# -------------------------------------------------------
# Encode / Decode Integer
# -------------------------------------------------------

print("Testing encode/decode...")

for _ in range(10000):
    n = random.randint(0, 2**64 - 1)

    py = base62.encode(n)
    rs = rust("encode", str(n))

    assert py == rs, f"Encode mismatch\nPython={py}\nRust={rs}"

    py = base62.decode(py)
    rs = int(rust("decode", rs))

    assert py == rs, f"Decode mismatch\nPython={py}\nRust={rs}"

print("✓ Integer encode/decode passed")


# -------------------------------------------------------
# Encode / Decode Bytes
# -------------------------------------------------------

print("Testing encodebytes/decodebytes...")

for _ in range(10000):
    b = random_bytes()

    py = base62.encodebytes(b)
    rs = rust("encodebytes", b.hex())

    assert py == rs, (
        f"EncodeBytes mismatch\n"
        f"Input={b.hex()}\n"
        f"Python={py}\n"
        f"Rust={rs}"
    )

    py = base62.decodebytes(py)
    rs = bytes.fromhex(rust("decodebytes", rs))

    assert py == rs, (
        f"DecodeBytes mismatch\n"
        f"Python={py.hex()}\n"
        f"Rust={rs.hex()}"
    )

print("✓ Byte encode/decode passed")

print()
print("=" * 50)
print("ALL DIFFERENTIAL TESTS PASSED")
print("=" * 50)