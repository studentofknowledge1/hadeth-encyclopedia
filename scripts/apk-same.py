#!/usr/bin/env python3
"""Whether a signed APK is the unsigned one and its signature, and not a byte else.

    scripts/apk-same.py <unsigned.apk> <signed.apk>

An APK is a zip: its files, then the list of them, then the end, which says where the list begins. The signature is a block
between the files and the list (Android's APK Signature Scheme v2 and v3). So the files, the list and the end must be the same
in both but for where the list begins, and the block may hold only the two schemes' signatures and zeros.
scripts/sign-android.sh asks this outside the container that signed: whatever that one put in the package would show here.
"""

import struct
import sys
from pathlib import Path

END = b"PK\x05\x06"
END_LENGTH = 22
MAGIC = b"APK Sig Block 42"
V2, V3, PADDING = 0x7109871A, 0xF05368C0, 0x42726577
PAGE = 4096
# a signature of ours, both schemes and the certificate in each, is about 2 KB
SIGNATURE_MOST = 4096


class Different(Exception):
    pass


def parts(apk: bytes) -> tuple[bytes, bytes, bytes, bytes]:
    """The files, the signature's block (empty without one), the list of the files, and the end without the list's place."""
    at = len(apk) - END_LENGTH
    if at < 0 or apk[at : at + 4] != END or apk[-2:] != b"\0\0":
        raise Different("it does not end as a zip without a comment")
    size, start = struct.unpack_from("<II", apk, at + 12)
    if start + size != at:
        raise Different("there is something between the list of its files and its end")
    end = apk[at : at + 16] + apk[at + 20 :]
    block = start
    if apk[start - 16 : start] == MAGIC:
        length = struct.unpack_from("<Q", apk, start - 24)[0]
        block = start - length - 8
        if block < 0 or struct.unpack_from("<Q", apk, block)[0] != length:
            raise Different("the signature's block has two lengths")
    return apk[:block], apk[block:start], apk[start:at], end


def check_block(block: bytes) -> None:
    at, last, signatures = 8, len(block) - 24, 0
    while at < last:
        length, kind = struct.unpack_from("<QI", block, at)
        value = block[at + 12 : at + 8 + length]
        at += 8 + length
        if length < 4 or at > last:
            raise Different("the signature's block is broken")
        if kind == PADDING:
            if any(value):
                raise Different("the signature's padding is not zeros")
        elif kind in (V2, V3):
            signatures += len(value)
        else:
            raise Different(f"the signature's block has a part of another kind: {kind:#010x}")
    if not 0 < signatures <= SIGNATURE_MOST:
        raise Different(f"the signatures are {signatures} bytes")


def check(unsigned: bytes, signed: bytes) -> None:
    files, block, names, end = parts(unsigned)
    if block:
        raise Different("the unsigned one has a signature")
    signed_files, signed_block, signed_names, signed_end = parts(signed)
    if not signed_block:
        raise Different("it has no signature")
    # zeros may come before the block, to begin it at a page
    rest = signed_files[len(files) :]
    if signed_files[: len(files)] != files or any(rest) or len(rest) >= PAGE:
        raise Different("its files are not the unsigned one's")
    if (signed_names, signed_end) != (names, end):
        raise Different("the list of its files is not the unsigned one's")
    check_block(signed_block)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    try:
        check(Path(sys.argv[1]).read_bytes(), Path(sys.argv[2]).read_bytes())
    except (Different, struct.error) as error:
        sys.exit(f"FAILED: {sys.argv[2]} is more than the unsigned APK and its signature: {error}")
