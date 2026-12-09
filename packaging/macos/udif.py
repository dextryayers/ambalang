#!/usr/bin/env python3
"""Bungkus image mentah dadi .dmg UDIF utawa verifikasi asile.

UDIF minangka format kontainer .dmg: data fork (filesystem mentah), XML
plist sing njlentrehake blok (blkx), banjur trailer 512 bait kanthi magic
'koly'. Image tanpa kompresi kaya iki bisa digawe saka Linux lan dipasang
dening hdiutil ing macOS.

Panggunaan:
    udif.py <image-mentah> <output.dmg>
    udif.py --verify <output.dmg>
"""

import base64
import binascii
import os
import struct
import sys
import uuid

KOLY_SIZE = 512
SECTOR = 512
CHECKSUM_CRC32 = 2
CHECKSUM_BITS = 32
MISH_SIZE = 0xCC
RUN_SIZE = 0x28


def _pad_sector(data):
    remainder = len(data) % SECTOR
    if remainder == 0:
        return data
    return data + b"\0" * (SECTOR - remainder)


def _checksum_field(crc):
    return struct.pack(">II", CHECKSUM_CRC32, CHECKSUM_BITS) + struct.pack(
        ">32I", crc, *([0] * 31)
    )


def _blkx(sector_count, data_length, crc):
    """Siji partisi mentah (BT_RAW) kanggo kabeh data fork."""
    mish = struct.pack(
        ">IIQQQII",
        0x6D697368,  # 'mish'
        1,  # info version
        0,  # first sector
        sector_count,
        0,  # data start
        0,  # decompressed buffer requested
        2,  # blocks descriptor
    )
    mish += b"\0" * 24  # reserved1
    mish += struct.pack(">II", CHECKSUM_CRC32, CHECKSUM_BITS)
    mish += struct.pack(">I", crc)
    mish += struct.pack(">I", 0)
    mish += b"\0" * 120  # reserved4
    mish += struct.pack(">I", 1)  # blocks run count
    assert len(mish) == MISH_SIZE, len(mish)

    run = struct.pack(
        ">IIQQQQ",
        1,  # BT_RAW
        0,  # reserved
        0,  # sector start
        sector_count,
        0,  # compressed offset
        data_length,
    )
    assert len(run) == RUN_SIZE, len(run)
    return mish + run


def _plist(blkx):
    encoded = base64.b64encode(blkx).decode("ascii")
    return (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" '
        '"http://www.apple.com/DTDs/PropertyList-1.0.dtd">\n'
        '<plist version="1.0">\n'
        "<dict>\n"
        "  <key>resource-fork</key>\n"
        "  <dict>\n"
        "    <key>blkx</key>\n"
        "    <array>\n"
        "      <dict>\n"
        "        <key>Attributes</key><string>0x0050</string>\n"
        "        <key>CFName</key><string>Ambalang</string>\n"
        "        <key>Data</key><data>%s</data>\n"
        "        <key>ID</key><string>2</string>\n"
        "        <key>Name</key><string>Ambalang</string>\n"
        "      </dict>\n"
        "    </array>\n"
        "  </dict>\n"
        "</dict>\n"
        "</plist>\n" % encoded
    ).encode("utf-8")


def wrap(raw_path, out_path):
    with open(raw_path, "rb") as handle:
        data = _pad_sector(handle.read())
    if not data:
        raise SystemExit("input kosong: %s" % raw_path)

    sector_count = len(data) // SECTOR
    data_crc = binascii.crc32(data) & 0xFFFFFFFF
    plist = _plist(_blkx(sector_count, len(data), data_crc))
    # Checksum utama = CRC32 saka checksum blkx (padha karo libdmg-hfsplus).
    master_crc = binascii.crc32(struct.pack(">I", data_crc)) & 0xFFFFFFFF

    koly = bytearray()
    koly += b"koly"
    koly += struct.pack(">III", 4, KOLY_SIZE, 1)  # versi, header, flag
    koly += struct.pack(">QQQ", 0, 0, len(data))  # running, offset, dawa data
    koly += struct.pack(">QQ", 0, 0)  # resource fork
    koly += struct.pack(">II", 1, 1)  # nomer lan cacah segmen
    koly += uuid.uuid4().bytes
    koly += _checksum_field(data_crc)
    koly += struct.pack(">QQ", len(data), len(plist))  # offset lan dawa XML
    koly += b"\0" * 120
    koly += _checksum_field(master_crc)
    koly += struct.pack(">I", 1)  # varian image piranti
    koly += struct.pack(">Q", sector_count)
    koly += struct.pack(">III", 0, 0, 0)
    assert len(koly) == KOLY_SIZE, len(koly)

    with open(out_path, "wb") as handle:
        handle.write(data)
        handle.write(plist)
        handle.write(koly)


def verify(path):
    with open(path, "rb") as handle:
        total = os.fstat(handle.fileno()).st_size
        if total <= KOLY_SIZE:
            raise SystemExit("dudu DMG UDIF: berkas cendhak banget")
        handle.seek(total - KOLY_SIZE)
        koly = handle.read(KOLY_SIZE)
        handle.seek(0)
        blob = handle.read()

    if koly[:4] != b"koly":
        raise SystemExit("dudu DMG UDIF: magic dudu 'koly'")
    version, header_size = struct.unpack(">II", koly[4:12])
    data_offset, data_len = struct.unpack(">QQ", koly[24:40])
    checksum_type, checksum_bits = struct.unpack(">II", koly[80:88])
    stored = struct.unpack(">I", koly[88:92])[0]
    xml_offset, xml_len = struct.unpack(">QQ", koly[216:232])
    sector_count = struct.unpack(">Q", koly[492:500])[0]

    if version != 4 or header_size != KOLY_SIZE:
        raise SystemExit("header UDIF ora dikenali (versi %d)" % version)
    data = blob[data_offset : data_offset + data_len]
    actual = binascii.crc32(data) & 0xFFFFFFFF
    if checksum_type != CHECKSUM_CRC32 or checksum_bits != CHECKSUM_BITS:
        raise SystemExit("jinis checksum ora dikenali")
    if stored != actual:
        raise SystemExit(
            "checksum CRC32 ora cocog: trailer %08x, nyata %08x" % (stored, actual)
        )
    if sector_count != len(data) // SECTOR:
        raise SystemExit("cacah sektor ora cocog")
    if xml_offset != data_len or xml_len == 0:
        raise SystemExit("XML plist ora ana ing posisi sing bener")
    plist = blob[xml_offset : xml_offset + xml_len]
    if b"<plist" not in plist or not plist.rstrip().endswith(b"</plist>"):
        raise SystemExit("XML plist ora valid")
    print(
        "OK: %s (%d bait data, plist %d bait, CRC32 %08x, %d sektor)"
        % (path, len(data), len(plist), actual, sector_count)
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
