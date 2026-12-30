// The version resource of ALUNA's engine exes, written as a .res file (no rc.exe needed).
fn aluna_version_res() {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    fn wide(s: &str) -> Vec<u8> {
        s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
    }
    fn pad(v: &mut Vec<u8>) {
        while v.len() % 4 != 0 {
            v.push(0);
        }
    }
    // One block of VS_VERSIONINFO: lengths, type, key, value, children.
    fn block(key: &str, text: bool, value: &[u8], children: &[Vec<u8>]) -> Vec<u8> {
        let count = if text { value.len() / 2 } else { value.len() };
        let mut b = vec![0, 0];
        b.extend((count as u16).to_le_bytes());
        b.extend(u16::from(text).to_le_bytes());
        b.extend(wide(key));
        pad(&mut b);
        b.extend(value);
        for child in children {
            pad(&mut b);
            b.extend(child);
        }
        let len = (b.len() as u16).to_le_bytes();
        b[..2].copy_from_slice(&len);
        b
    }
    // signature, struct version, file 0.4, product 0.4, mask, flags, NT, application
    let fixed: Vec<u8> = [0xFEEF04BDu32, 0x10000, 4, 0, 4, 0, 0x3F, 0, 0x40004, 1, 0, 0, 0]
        .iter().flat_map(|n| n.to_le_bytes()).collect();
    let strings: Vec<Vec<u8>> = [("ProductName", "ALUNA"), ("FileDescription", "ALUNA"), ("FileVersion", "0.4"), ("ProductVersion", "0.4")]
        .iter().map(|(k, v)| block(k, true, &wide(v), &[])).collect();
    let table = block("040904B0", true, &[], &strings);
    let translation = block("Translation", false, &[0x09, 0x04, 0xB0, 0x04], &[]);
    let info = block("VS_VERSION_INFO", false, &fixed, &[
        block("StringFileInfo", true, &[], &[table]),
        block("VarFileInfo", true, &[], &[translation]),
    ]);
    // A .res file: an empty entry, then RT_VERSION (16), name 1.
    let entry = |size: u32, kind: u16, name: u16, flags: u16, lang: u16| {
        let mut e = Vec::new();
        e.extend(size.to_le_bytes());
        e.extend(32u32.to_le_bytes());
        for n in [0xFFFF, kind, 0xFFFF, name, 0, 0, flags, lang, 0, 0, 0, 0] {
            e.extend(u16::to_le_bytes(n));
        }
        e
    };
    let mut res = entry(0, 0, 0, 0, 0);
    res.extend(entry(info.len() as u32, 16, 1, 0x30, 0x409));
    res.extend(info);
    pad(&mut res);
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("aluna-version.res");
    std::fs::write(&out, res).expect("writing the version resource");
    println!("cargo:rustc-link-arg-bins={}", out.display());
}
