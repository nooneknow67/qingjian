#!/usr/bin/env python3
"""下载 Firefox Translations（Bergamot / intgemm）离线 MT 模型三件套并解压到 data/mt/<src>-<trg>/。

    tools/release/fetch-mt.py --src en --trg de
    tools/release/fetch-mt.py --src zh --trg en --verify

模型取自 Mozilla Remote Settings 生产集合 `translations-models-v2`，附件在 Firefox
Settings CDN（zstd 压缩）。解压后的裸 bin / spm / lex 命名与 `crates/qingjian-translate/src/mt.rs`
的候选文件名对齐；解压后按记录里的 decompressedHash（SHA-256）核对。

缓存的压缩包跟随 cargo target-dir（见 _cache_dir），不进 git。依赖 `zstandard` Python 包。
"""

from __future__ import annotations

import argparse
import json
import sys
import zstandard as zstd
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(Path(__file__).resolve().parent))
from mirror import sha256  # noqa: E402

RECORDS_URL = (
    "https://firefox.settings.services.mozilla.com/v1/buckets/main/"
    "collections/translations-models-v2/records"
)
CDN_ROOT = "https://firefox-settings-attachments.cdn.mozilla.net"
SUPPORTED_MAJOR = 3

# fileType → 解压后的正式文件名模板（{flat} = 去连字符的语言对，如 ende）
NAME_BY_TYPE = {
    "model": "model.{flat}.intgemm.alphas.bin",
    "vocab": "vocab.{flat}.spm",
    "lex": "lex.50.50.{flat}.s2t.bin",
}


def _major(version: str) -> int:
    return int(version.split(".")[0]) if version.split(".")[0].isdigit() else 0


def _cache_dir() -> Path:
    cfg = ROOT / ".cargo/config.toml"
    if cfg.exists():
        for line in cfg.read_text("utf-8").splitlines():
            if "target-dir" in line:
                _, _, rhs = line.partition("=")
                rhs = rhs.strip().strip('"')
                base = Path(rhs) if Path(rhs).is_absolute() else ROOT / rhs
                return base / "installer" / "mt-cache"
    return ROOT / "target" / "installer" / "mt-cache"


def fetch_records() -> list[dict]:
    from mirror import fetch_bytes

    body = fetch_bytes([RECORDS_URL]).decode("utf-8")
    data = json.loads(body)["data"]
    out = []
    for item in data:
        att = item.get("attachment")
        if not att:
            continue
        out.append(
            {
                "name": item.get("name", ""),
                "file_type": item.get("fileType", ""),
                "src": item.get("sourceLanguage", ""),
                "trg": item.get("targetLanguage", ""),
                "version": item.get("version", "0"),
                "hash": item.get("decompressedHash"),
                "location": att.get("location", ""),
            }
        )
    return out


def pick(records: list[dict], file_type: str, src: str, trg: str) -> dict | None:
    hits = [
        r
        for r in records
        if r["file_type"] == file_type and r["src"] == src and r["trg"] == trg
        and _major(r["version"]) == SUPPORTED_MAJOR
    ]
    if not hits:
        return None
    hits.sort(key=lambda r: [int(x) if x.isdigit() else 0 for x in r["version"].split(".")])
    return hits[-1]


def decompress(zst_path: Path, out_path: Path, expected_hash: str | None) -> None:
    dctx = zstd.ZstdDecompressor()
    with zst_path.open("rb") as fh_in, out_path.open("wb") as fh_out:
        dctx.copy_stream(fh_in, fh_out)
    if expected_hash and sha256(out_path) != expected_hash:
        out_path.unlink(missing_ok=True)
        sys.exit(f"{out_path.name}: 解压后 SHA-256 与记录不符")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", required=True)
    ap.add_argument("--trg", required=True)
    ap.add_argument("--verify", action="store_true", help="不联网，只核对已解压文件")
    args = ap.parse_args()

    pair = f"{args.src}-{args.trg}"
    flat = pair.replace("-", "")
    out_dir = ROOT / "data" / "mt" / pair
    cache = _cache_dir()
    cache.mkdir(parents=True, exist_ok=True)

    records = fetch_records()
    out_dir.mkdir(parents=True, exist_ok=True)

    for file_type, name_tmpl in NAME_BY_TYPE.items():
        rec = pick(records, file_type, args.src, args.trg)
        if rec is None:
            print(f"[skip] {pair} 无 {file_type} 记录")
            continue
        out_name = name_tmpl.format(flat=flat)
        out_path = out_dir / out_name
        zst_path = cache / f"{flat}-{file_type}.zst"

        if args.verify:
            if not out_path.is_file():
                sys.exit(f"缺少 {out_path}")
            if rec["hash"] and sha256(out_path) != rec["hash"]:
                sys.exit(f"{out_path} 哈希不符")
            print(f"[ok] {out_path.name}")
            continue

        if not zst_path.is_file():
            from mirror import fetch_bytes

            blob = fetch_bytes([f"{CDN_ROOT}/{rec['location']}"])
            zst_path.write_bytes(blob)
        decompress(zst_path, out_path, rec["hash"])
        print(f"[fetched] {out_path.relative_to(ROOT)}")

    print(f"完成：{out_dir.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
