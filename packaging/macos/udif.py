#!/usr/bin/env python3
"""Bungkus image mentah dadi .dmg UDIF (koly trailer) utawa verifikasi.

UDIF minangka format kontainer .dmg: data fork (filesystem mentah) banjur
trailer 512 bait kanthi magic 'koly'. Image tanpa kompresi kaya iki cukup
dipasang dening hdiutil ing macOS, lan bisa digawe saka Linux.

Panggunaan:
    udif.py <image-mentah> <output.dmg>
    udif.py --verify <output.dmg>
"""

import binascii
import os
import struct
import sys
import uuid

KOLY_SIZE = 512
SECTOR = 512
CHECKSUM_CRC32 = 2
CHECKSUM_BITS = 32


def _pad_sector(data):
    remainder = len(data) % SECTOR
    if remainder == 0:
        return data
    return data + b"\0" * (SECTOR - remainder)


def _checksums(crc):
    return struct.pack(">II", CHECKSUM_CRC32, CHECKSUM_BITS) + struct.pack(
        ">32I", crc, *([0] * 31)
    )


def wrap(raw_path, out_path):
    with open(raw_path, "rb") as handle:
        data = handle.read()
    if not data:
        raise SystemExit("input kosong: %s" % raw_path)
    data = _pad_sector(data)
    crc = binascii.crc32(data) & 0xFFFFFFFF

    koly = bytearray()
    koly += b"koly"
    koly += struct.pack(">III", 4, KOLY_SIZE, 1)  # versi, header, flag
    koly += struct.pack(">QQQ", 0, 0, len(data))  # running, data offset, dawa
    koly += struct.pack(">QQ", 0, 0)  # resource fork
    koly += struct.pack(">II", 1, 1)  # nomer lan cacah segmen
    koly += uuid.uuid4().bytes
    koly += _checksums(crc)  # checksum data fork
    koly += struct.pack(">QQ", 0, 0)  # metadata XML
    koly += b"\0" * 120
    koly += _checksums(crc)  # checksum utama
    koly += struct.pack(">I", 1)  # varian image piranti
    koly += struct.pack(">Q", len(data) // SECTOR)  # cacah sektor
    koly += struct.pack(">III", 0, 0, 0)
    assert len(koly) == KOLY_SIZE, len(koly)

    with open(out_path, "wb") as handle:
        handle.write(data)
        handle.write(koly)


def verify(path):
    with open(path, "rb") as handle:
        total = os.fstat(handle.fileno()).st_size
        if total <= KOLY_SIZE:
            raise SystemExit("dudu DMG UDIF: berkas cendhak banget")
        handle.seek(total - KOLY_SIZE)
        koly = handle.read(KOLY_SIZE)
        handle.seek(0)
        data = handle.read(total - KOLY_SIZE)

    if koly[:4] != b"koly":
        raise SystemExit("dudu DMG UDIF: magic dudu 'koly'")
    version, header_size = struct.unpack(">II", koly[4:12])
    data_len = struct.unpack(">Q", koly[32:40])[0]
    checksum_type, checksum_bits = struct.unpack(">II", koly[80:88])
    stored = struct.unpack(">I", koly[88:92])[0]
    sector_count = struct.unpack(">Q", koly[492:500])[0]
    actual = binascii.crc32(data) & 0xFFFFFFFF

    if version != 4 or header_size != KOLY_SIZE:
        raise SystemExit("header UDIF ora dikenali (versi %d)" % version)
    if data_len != len(data):
        raise SystemExit(
            "dawa data fork ora cocog: trailer %d, nyata %d" % (data_len, len(data))
        )
    if checksum_type != CHECKSUM_CRC32 or checksum_bits != CHECKSUM_BITS:
        raise SystemExit("jinis checksum ora dikenali")
    if stored != actual:
        raise SystemExit(
            "checksum CRC32 ora cocog: trailer %08x, nyata %08x" % (stored, actual)
        )
    if sector_count != len(data) // SECTOR:
        raise SystemExit("cacah sektor ora cocog")
    print(
        "OK: %s (%d bait, CRC32 %08x, %d sektor)"
        % (path, len(data), actual, sector_count)
    )


def main(argv):
    if len(argv) == 3 and argv[1] == "--verify":
        verify(argv[2])
        return 0
    if len(argv) == 3:
        wrap(argv[1], argv[2])
        print(argv[2])
        return 0
    sys.stderr.write(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
