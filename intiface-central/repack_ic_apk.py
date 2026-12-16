"""把官方 Intiface Central APK 改包名共存，并替换带 fn010 的 engine .so。

用法:
  python repack_ic_apk.py --work <解包目录> --arm64 <新arm64.so> \
      [--armv7 <新armv7.so>] --java <java.exe> --apktool <apktool.jar> \
      --apksigner-jar <apksigner.jar> --zipalign <zipalign.exe> \
      --keystore <签名.jks> --store-pass <密码> --key-alias <别名> \
      --out <输出.apk>

所有路径/凭据都由调用方提供，脚本里不含任何本机绝对路径或密码。
前置步骤: 先用 `java -jar apktool.jar d 官方.apk -o <解包目录> -f` 解包。
"""
import argparse, shutil, subprocess, pathlib

OLD = "com.nonpolynomial.intiface_central"
NEW = "com.fn010.intiface_central"
LABEL_OLD = "Intiface Central"
LABEL_NEW = "Intiface FN010 Bridge"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True, help="apktool 解包目录")
    ap.add_argument("--arm64", required=True, help="带 fn010 的 arm64 .so")
    ap.add_argument("--armv7", help="带 fn010 的 armv7 .so（可选）")
    ap.add_argument("--java", default="java")
    ap.add_argument("--apktool", required=True)
    ap.add_argument("--apksigner-jar", required=True)
    ap.add_argument("--zipalign", required=True)
    ap.add_argument("--keystore", required=True)
    ap.add_argument("--store-pass", default=None, help="不填则从环境变量 APK_STORE_PASS 读")
    ap.add_argument("--key-alias", default="fn010")
    ap.add_argument("--key-pass", default=None, help="不填则从环境变量 APK_KEY_PASS 读")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    import os
    store_pass = args.store_pass or os.environ.get("APK_STORE_PASS")
    key_pass = args.key_pass or os.environ.get("APK_KEY_PASS")
    if not store_pass or not key_pass:
        raise SystemExit("请通过 --store-pass/--key-pass 或环境变量 APK_STORE_PASS/APK_KEY_PASS 提供密码")

    work = pathlib.Path(args.work)
    old_slash, new_slash = OLD.replace(".", "/"), NEW.replace(".", "/")

    # 1. 全量替换包名（点号、斜杠两种形式）
    count = 0
    for p in work.rglob("*"):
        if not p.is_file() or p.suffix.lower() not in (".xml", ".smali", ".json", ".properties", ".txt"):
            continue
        try:
            d = p.read_bytes()
        except Exception:
            continue
        n = d.replace(OLD.encode(), NEW.encode()).replace(old_slash.encode(), new_slash.encode())
        if n != d:
            p.write_bytes(n)
            count += 1
    print("patched package refs in", count, "files")

    # 2. 重命名 smali 目录
    for base in ("smali", "smali_classes2", "smali_classes3"):
        src = work / base / "com" / "nonpolynomial" / "intiface_central"
        if src.exists():
            dst = work / base / "com" / "fn010" / "intiface_central"
            dst.parent.mkdir(parents=True, exist_ok=True)
            if dst.exists():
                shutil.rmtree(dst)
            shutil.move(str(src), str(dst))
            print("moved", src.relative_to(work), "->", dst.relative_to(work))

    # 3. 替换 .so
    targets = [("arm64-v8a", pathlib.Path(args.arm64))]
    if args.armv7:
        targets.append(("armeabi-v7a", pathlib.Path(args.armv7)))
    for abi, src in targets:
        dst = work / "lib" / abi / "librust_lib_intiface_central.so"
        print("replace", dst.relative_to(work), "size", src.stat().st_size)
        shutil.copy2(src, dst)

    # 4. 改应用名
    manifest = work / "AndroidManifest.xml"
    d = manifest.read_text(encoding="utf-8")
    d = d.replace(f'android:label="{LABEL_OLD}"', f'android:label="{LABEL_NEW}"')
    manifest.write_text(d, encoding="utf-8")

    out = pathlib.Path(args.out).resolve()
    tmp_unsigned = out.with_name(out.stem + "-unsigned.apk")
    tmp_aligned = out.with_name(out.stem + "-aligned.apk")

    # 5. 构建
    subprocess.run([args.java, "-jar", args.apktool, "b", str(work), "-o", str(tmp_unsigned)], check=True)
    print("built unsigned")

    # 6. 对齐
    subprocess.run([args.zipalign, "-f", "4", str(tmp_unsigned), str(tmp_aligned)], check=True)
    print("aligned")

    # 7. 签名
    subprocess.run([args.java, "-jar", args.apksigner_jar, "sign",
                    "--ks", args.keystore, "--ks-key-alias", args.key_alias,
                    "--ks-pass", "pass:" + store_pass, "--key-pass", "pass:" + key_pass,
                    "--v1-signing-enabled", "true", "--v2-signing-enabled", "true",
                    "--out", str(out), str(tmp_aligned)], check=True)
    print("signed", out, out.stat().st_size)

    # 8. 验签
    subprocess.run([args.java, "-jar", args.apksigner_jar, "verify", "--print-certs", str(out)], check=True)


if __name__ == "__main__":
    main()
