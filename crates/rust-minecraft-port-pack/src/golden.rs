//! Golden samples: 13 real Modrinth jars, their sha512 and the verdict `check`
//! must keep. A change to the rules, the carry or the census that moves one of
//! these is caught here. These tests download (network) and are slow, so they
//! are `#[ignore]`d:
//!
//! ```text
//! cargo test -p rust-minecraft-port-pack -- --ignored golden
//! ```
//!
//! The samples are seven **Partly** (content ports, some code doesn't) and six
//! **Doesn't run** (performance, libraries, UI). No real mod here is **Works**:
//! a Java mod that registers blocks and gives them shapes always carries some
//! code, so a real `Works` jar is rare; that path is covered by the synthetic
//! test in `check.rs`.

use std::fs;
use std::io::Read;
use std::path::PathBuf;

use sha2::{Digest, Sha512};

use crate::check::{self, Verdict};

const USER_AGENT: &str = "ludovic111/rust-minecraft golden-sample (docs/mod-browser.md)";

/// (download url, sha512, expected verdict, label)
const GOLDEN: &[(&str, &str, Verdict, &str)] = &[
    (
        "https://cdn.modrinth.com/data/GmwLse2I/versions/jVdb0r4W/mcw-mcwfences-1.2.1-mc1.21.1neoforge.jar",
        "9bf496a8db8c6074ab32374042ae15e87fe87d897e21de29d459556fa8d7d0e73f2718f28a0236181cfb3c1bc66c776b4d079f0a7084696ad490275ab1b9eb6e",
        Verdict::Partly,
        "macaws-fences-and-walls",
    ),
    (
        "https://cdn.modrinth.com/data/BAscRYKm/versions/eqVowbGc/chipped-neoforge-1.21.1-4.0.2.jar",
        "f3083b01267e7c674c4b42f45a317c93ee7723443cba2051fe5bc593638b533b0fe90699e2101661c934dff458eab693cce4e188533bfe977778c249563a2fa5",
        Verdict::Partly,
        "chipped",
    ),
    (
        "https://cdn.modrinth.com/data/R2OftAxM/versions/XTVZDOol/FarmersDelight-1.21.1-1.3.4.jar",
        "1f6f8796469f747cff36f477b4f589a3d69613882399f9ee7f86db36c7bca9aa4828731f43db15dc6c7f5a4c1bbe3d4092a232e8cef010b09cec0581848fda90",
        Verdict::Partly,
        "farmers-delight",
    ),
    (
        "https://cdn.modrinth.com/data/LNytGWDc/versions/UjX6dr61/create-1.21.1-6.0.10.jar",
        "11cc8fc049d2f67f6548c7abfada6b82a3adb5c7ca410a742de04bbca76e03862c518721b88d806f6e6d768a4d68531fdb903a85859b25d1484d550cc7bafd4b",
        Verdict::Partly,
        "create",
    ),
    (
        "https://cdn.modrinth.com/data/AANobbMI/versions/obF6foHi/sodium-fabric-0.8.14-beta.3%2Bmc1.21.1.jar",
        "65eae118c068a739cc7797454f476fc91586cf07094aa50413f479dfb8101edb000fbf191bec2c9d8289246fac2d2edbbb0eb29535fe189060f05b6ff93914bb",
        Verdict::No,
        "sodium",
    ),
    (
        "https://cdn.modrinth.com/data/P7dR8mSH/versions/5SwzqWUu/fabric-api-0.116.18%2B1.21.1.jar",
        "9f721c253ae2e9823cb548e8ec132c9928f80a65184e9b8dcfc489a8d632df20cbfea1e65ff8a4333bdb295c41fbe2228b43e4d41c7355d42ed4637a785840a1",
        Verdict::No,
        "fabric-api",
    ),
    (
        "https://cdn.modrinth.com/data/9s6osm5g/versions/HpMb5wGb/cloth-config-15.0.140-fabric.jar",
        "1b3f5db4fc1d481704053db9837d530919374bf7518d7cede607360f0348c04fc6347a3a72ccfef355559e1f4aef0b650cd58e5ee79c73b12ff0fc2746797a00",
        Verdict::No,
        "cloth-config",
    ),
    (
        "https://cdn.modrinth.com/data/u6dRKJwZ/versions/Eynzc0hl/jei-1.21.1-neoforge-19.76.1.484.jar",
        "ba1534370217b888f4cec4381139029745ff99339fe8b0a787c10d9aa1544d178fa621766a26b01a4ea6503a249e1a3ae20275de5787aa107dff4ac007d9a9e8",
        Verdict::No,
        "jei",
    ),
    (
        "https://cdn.modrinth.com/data/LOpKHB2A/versions/sE6fMBGR/waystones-neoforge-1.21.1-21.1.47.jar",
        "24ee96445e68827b66d4e64e9670c6df4a635300afab7909a99764bf00182d1d0ea48808ae2d5041143dbad425662068f9ccdc55ad21bbdf9ed9e64f7c9e4d35",
        Verdict::Partly,
        "waystones",
    ),
    (
        "https://cdn.modrinth.com/data/lhGA9TYQ/versions/WklfM1A0/architectury-13.0.12-fabric.jar",
        "e436b24aa54f9401bd0c3bfff95fd8df1fe44ebb7ea6e41aca0b337e09413265fbf96761065b8d7ebf3fabe45bd0fad0dee43d302efbf43e7bb8853dc9c821af",
        Verdict::No,
        "architectury-api",
    ),
    (
        "https://cdn.modrinth.com/data/1IjD5062/versions/kSPJ4hQv/continuity-3.0.0%2B1.21.jar",
        "3601ddb50f19142c087d32525bc0afcfb5f49a2e7477b6645a98ec191218739fdf3c6ac95cd298e826eb34fc533af43bb0e78c64e51292866ecabade4d14b13a",
        Verdict::No,
        "continuity",
    ),
    (
        "https://cdn.modrinth.com/data/RG50cUrX/versions/r1egimV5/Twigs-1.21.1-3.1.2.jar",
        "8edc6ce6baa785800b72b0ffad6cffef3217573cc091600b63e616ef91f3c2ee3598bb64c17deb228b6e79d54b32769348e5f524381e4f7af4b2215c10d1ab88",
        Verdict::Partly,
        "twigs",
    ),
    (
        "https://cdn.modrinth.com/data/KqGarsTT/versions/pei92x0V/compressed_blocks-1.2.0-neoforge-1.21.1.jar",
        "aeaba36eda520e0e465f1a92b861fbc51b20574fd529ea9cd79acb562977aa73aa779c1d14054b51ba5243f8ede4b1a05e925ec63dd6806750826d89dcde0af3",
        Verdict::Partly,
        "compressed-blocks",
    ),
];

fn fetch(url: &str, expected: &str) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    ureq::get(url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| format!("{url}: {e}"))?
        .into_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{url}: {e}"))?;
    let actual = format!("{:x}", Sha512::digest(&bytes));
    if actual != expected {
        return Err(format!("sha512 mismatch for {url}: got {actual}"));
    }
    Ok(bytes)
}

fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("port-pack-golden-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
#[ignore]
fn real_mods_keep_their_verdict() {
    for (url, sha512, expected, label) in GOLDEN {
        let bytes = fetch(url, sha512).unwrap_or_else(|e| panic!("{label}: {e}"));
        let work = dir(label);
        let jar = work.join("mod.jar");
        fs::write(&jar, &bytes).unwrap();
        let out = work.join("out");
        let check = check::check(&jar, &out).unwrap_or_else(|e| panic!("{label}: {e}"));
        assert_eq!(
            check.verdict, *expected,
            "{label}: {} — {} (skipped: {:?})",
            check.verdict.label(),
            check.summary,
            check.skipped
        );
    }
}

#[test]
#[ignore]
fn properties_are_read_from_bytecode() {
    for (url, sha512, _expected, label) in GOLDEN {
        let bytes = fetch(url, sha512).unwrap_or_else(|e| panic!("{label}: {e}"));
        let mut jar = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let (mut classes, mut with_props, mut chains, mut regs) =
            (0usize, 0usize, 0usize, 0usize);
        for i in 0..jar.len() {
            let mut entry = jar.by_index(i).unwrap();
            let name = entry.name().to_owned();
            if !name.ends_with(".class") {
                continue;
            }
            let mut b = Vec::new();
            entry.read_to_end(&mut b).unwrap();
            classes += 1;
            let props = crate::code::class_properties(&b);
            if !props.is_empty() {
                with_props += 1;
                chains += props.len();
            }
            regs += crate::code::block_registrations(&b).len();
        }
        println!(
            "{label}: {classes} classes, {with_props} with properties, {chains} chains, {regs} block ids"
        );
    }
}
