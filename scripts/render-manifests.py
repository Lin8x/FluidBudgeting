#!/usr/bin/env python3
"""Fill every packaging template with a release's version and SHA-256 hashes.

    scripts/render-manifests.py VERSION path/to/SHA256SUMS [--dist dist] [--out dist/manifests]

Hashes come only from SHA256SUMS (which CI signs), never from re-downloading.
Writes rendered copies to --out and updates the in-repo files that track the latest
release (packaging/nix/release.json, Pages AltStore source).
"""
import argparse, datetime, json, os, pathlib, re, shutil, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
TEMPLATES = [
    "packaging/linux/io.github.lin8x.fluidbudgeting.metainfo.xml",
    "packaging/flatpak/io.github.lin8x.fluidbudgeting.yml",
    "packaging/snap/snapcraft.yaml",
    "packaging/aur/fluidbudgeting-bin/PKGBUILD",
    "packaging/rpm/fluidbudgeting.spec",
    "packaging/homebrew/fluidbudgeting.rb",
    "packaging/winget/Lin8x.FluidBudgeting.yaml",
    "packaging/winget/Lin8x.FluidBudgeting.installer.yaml",
    "packaging/winget/Lin8x.FluidBudgeting.locale.en-US.yaml",
    "packaging/scoop/fluidbudgeting.json",
    "packaging/chocolatey/fluidbudgeting.nuspec",
    "packaging/chocolatey/tools/chocolateyinstall.ps1",
    "packaging/fdroid/io.github.lin8x.fluidbudgeting.yml",
]


def parse_sums(path):
    sums = {}
    for line in pathlib.Path(path).read_text().splitlines():
        m = re.match(r"^([0-9a-f]{64})\s+\*?(.+)$", line.strip())
        if m:
            sums[m.group(2)] = m.group(1)
    return sums


def render(text, version, sums, strict):
    today = datetime.date.today()
    a, b, c = (int(x) for x in re.findall(r"\d+", version)[:3])
    text = (text.replace("@VERSION@", version)
                .replace("@DATE@", today.isoformat())
                .replace("@RPMDATE@", today.strftime("%a %b %d %Y"))
                .replace("@VERSIONCODE@", str(a * 10000 + b * 100 + c)))

    def sub(m):
        name = m.group(2)
        if name not in sums:
            if strict:
                sys.exit(f"{name} is not in SHA256SUMS")
            return "0" * 64
        return sums[name].upper() if m.group(1) == "SHA256U" else sums[name]

    return re.sub(r"@(SHA256U?):([^@]+)@", sub, text)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("version")
    p.add_argument("sums")
    p.add_argument("--dist", default="dist")
    p.add_argument("--out", default="dist/manifests")
    p.add_argument("--lenient", action="store_true", help="allow assets missing from SHA256SUMS (local testing)")
    a = p.parse_args()
    version = a.version.lstrip("v")
    sums = parse_sums(a.sums)
    out = pathlib.Path(a.out)
    for t in TEMPLATES:
        src = ROOT / t
        dst = out / pathlib.Path(t).relative_to("packaging")
        dst.parent.mkdir(parents=True, exist_ok=True)
        dst.write_text(render(src.read_text(), version, sums, not a.lenient))
    # Files the Flatpak manifest references by relative path.
    for extra in ["packaging/linux/io.github.lin8x.fluidbudgeting.desktop", "packaging/chocolatey/tools/chocolateyuninstall.ps1", "packaging/chocolatey/tools/VERIFICATION.txt"]:
        dst = out / pathlib.Path(extra).relative_to("packaging")
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(ROOT / extra, dst)

    nix = {"version": version, "appimage": {arch: sums.get(f"FluidBudgeting-linux-{arch}.AppImage", "0" * 64) for arch in ("x86_64", "aarch64")}}
    (ROOT / "packaging/nix/release.json").write_text(json.dumps(nix, indent=2) + "\n")

    src = json.loads((ROOT / "apps/ios/altstore/source.json").read_text())
    ipa = pathlib.Path(a.dist) / "FluidBudgeting.ipa"
    entry = {
        "version": version,
        "buildVersion": str(int(datetime.datetime.now().timestamp())),
        "date": datetime.date.today().isoformat(),
        "localizedDescription": f"See https://github.com/Lin8x/FluidBudgeting/releases/tag/v{version}",
        "downloadURL": f"https://github.com/Lin8x/FluidBudgeting/releases/download/v{version}/FluidBudgeting.ipa",
        "size": ipa.stat().st_size if ipa.exists() else 0,
        "minOSVersion": "17.0",
    }
    if "FluidBudgeting.ipa" in sums:
        entry["sha256"] = sums["FluidBudgeting.ipa"]
    versions = [v for v in src["apps"][0]["versions"] if v["version"] != version]
    src["apps"][0]["versions"] = [entry] + versions[:9]
    (out / "altstore.json").write_text(json.dumps(src, indent=2) + "\n")
    print(f"Rendered {len(TEMPLATES)} manifests for {version} into {out}")


if __name__ == "__main__":
    main()
