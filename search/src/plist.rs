//! A binary property list read as `plutil -convert json` gives it, with no process started: Claude
//! Code 2.1.332 reads an organization's MDM profile (com.anthropic.claudecode.plist in /Library/
//! Managed Preferences) with plutil, which takes about 4 ms a file, and fewer reads that profile
//! for each command (perms.rs `policy`: the second check's finding 5). Only the binary form
//! (bplist00, the one macOS keeps managed preferences in), and only what JSON has a form for:
//! dictionaries with text keys, arrays, text, whole and real numbers, true and false. None for
//! anything else (an XML list, a date, data, a UID, a set, a broken file): plutil reads the file
//! then, as before, and refuses what Claude Code refuses ("a value plutil cannot convert to JSON
//! (a date or data value)").
// (read on macOS alone, where the profile is; its tests run everywhere)
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use crate::json::Json;

/// Most levels of arrays and dictionaries inside each other (a list that holds itself ends here).
const DEPTH: usize = 256;

/// The list's top object as JSON; None when it is not one this reads (see above).
pub fn json(b: &[u8]) -> Option<Json> {
    if b.len() < 8 + 32 || !b.starts_with(b"bplist00") {
        return None;
    }
    // (the trailer, its last 32 bytes: 6 unused, the size of an offset, of a reference, then the
    // number of objects, the top one and where the offset table starts, 8 bytes each)
    let t = &b[b.len() - 32..];
    let (osize, rsize) = (usize::from(t[6]), usize::from(t[7]));
    let count = usize::try_from(be(&t[8..16])?).ok()?;
    let top = usize::try_from(be(&t[16..24])?).ok()?;
    let table = usize::try_from(be(&t[24..32])?).ok()?;
    if !(1..=8).contains(&osize) || !(1..=8).contains(&rsize) || top >= count || table < 8 || table.checked_add(count.checked_mul(osize)?)? > b.len() - 32 {
        return None;
    }
    let offsets = (0..count).map(|i| usize::try_from(be(&b[table + i * osize..table + (i + 1) * osize])?).ok()).collect::<Option<Vec<usize>>>()?;
    Plist { b: &b[..table], offsets, rsize }.value(top, 0)
}

/// A number written in `s.len()` bytes, the highest first.
fn be(s: &[u8]) -> Option<u64> {
    (s.len() <= 8).then(|| s.iter().fold(0u64, |a, &x| (a << 8) | u64::from(x)))
}

/// The objects (the bytes before the offset table), where each starts, and a reference's size.
struct Plist<'a> {
    b: &'a [u8],
    offsets: Vec<usize>,
    rsize: usize,
}

impl Plist<'_> {
    fn value(&self, obj: usize, depth: usize) -> Option<Json> {
        if depth > DEPTH {
            return None;
        }
        let at = *self.offsets.get(obj)?;
        let m = *self.b.get(at).filter(|_| at >= 8)?;
        let info = m & 0x0f;
        match m >> 4 {
            0x0 => match info {
                0x8 => Some(Json::Bool(false)),
                0x9 => Some(Json::Bool(true)),
                _ => None,
            },
            // (a whole number of 1, 2, 4 or 8 bytes: the last signed, the others not)
            0x1 => {
                let n = 1usize << info;
                let v = be(self.b.get(at + 1..at + 1 + n).filter(|_| info <= 3)?)?;
                Some(Json::Num(if n == 8 { (v as i64).to_string() } else { v.to_string() }))
            }
            0x2 => {
                let s = self.b.get(at + 1..at + 1 + (1usize << info)).filter(|_| info == 2 || info == 3)?;
                let v = if info == 2 { f64::from(f32::from_bits(u32::try_from(be(s)?).ok()?)) } else { f64::from_bits(be(s)?) };
                v.is_finite().then(|| Json::Num(format!("{v}")))
            }
            // (text: one byte a character, ASCII; or UTF-16, the high byte first)
            0x5 => {
                let (n, start) = self.count(at, info)?;
                let s = self.b.get(start..start.checked_add(n)?)?;
                s.is_ascii().then(|| Json::Str(String::from_utf8_lossy(s).into_owned()))
            }
            0x6 => {
                let (n, start) = self.count(at, info)?;
                let s = self.b.get(start..start.checked_add(n.checked_mul(2)?)?)?;
                let units: Vec<u16> = s.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
                String::from_utf16(&units).ok().map(Json::Str)
            }
            0xA => {
                let (n, start) = self.count(at, info)?;
                (0..n).map(|i| self.value(self.reference(start, i)?, depth + 1)).collect::<Option<Vec<Json>>>().map(Json::Arr)
            }
            // (a dictionary: its keys' references, then its values', each key text)
            0xD => {
                let (n, start) = self.count(at, info)?;
                let mut fields = Vec::with_capacity(n.min(1024));
                for i in 0..n {
                    let Json::Str(k) = self.value(self.reference(start, i)?, depth + 1)? else { return None };
                    fields.push((k, self.value(self.reference(start, n.checked_add(i)?)?, depth + 1)?));
                }
                Some(Json::Obj(fields))
            }
            _ => None,
        }
    }

    /// How many an object of kind text, array or dictionary holds (its low four bits, or 15 and
    /// a whole number after them), and where they start.
    fn count(&self, at: usize, info: u8) -> Option<(usize, usize)> {
        if info != 0x0f {
            return Some((usize::from(info), at + 1));
        }
        let m = *self.b.get(at + 1)?;
        let n = 1usize << (m & 0x0f);
        if m >> 4 != 0x1 || n > 8 {
            return None;
        }
        Some((usize::try_from(be(self.b.get(at + 2..at + 2 + n)?)?).ok()?, at + 2 + n))
    }

    /// The `i`th reference of a list of them starting at `start`.
    fn reference(&self, start: usize, i: usize) -> Option<usize> {
        let at = start.checked_add(i.checked_mul(self.rsize)?)?;
        usize::try_from(be(self.b.get(at..at.checked_add(self.rsize)?)?)?).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// {"permissions": {"deny": ["Read(./x)"], "ask": ["Bash(rm:*)"]}, "n": 7, "on": true}, as
    /// Python's plistlib writes it in binary (FMT_BINARY, key order kept).
    const SMALL: &str = "62706c6973743030d3010203040b0c5b7065726d697373696f6e73516e526f6ed2050607095464656e795361736ba1085952656164282e2f7829a10a5a4261736828726d3a2a29100709080f1b1d20252a2e303a3c47490000000000000101000000000000000d0000000000000000000000000000004a";

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    #[test]
    fn a_binary_list_as_plutil_gives_it() {
        let j = json(&hex(SMALL)).expect("read");
        assert_eq!(crate::perms::all_lists(&j, "deny"), ["Read(./x)"]);
        assert_eq!(crate::perms::all_lists(&j, "ask"), ["Bash(rm:*)"]);
        assert_eq!((j.get("n").and_then(Json::int), j.get("on").and_then(Json::bool)), (Some(7), Some(true)));
        // (anything else: plutil reads it)
        let mut cut = hex(SMALL);
        cut.truncate(cut.len() - 1);
        for b in [&b"<?xml version=\"1.0\"?><plist><dict/></plist>"[..], b"bplist00", &cut] {
            assert!(json(b).is_none());
        }
        // (a list that holds itself)
        assert!(json(&hex("62706c6973743030a10008000000000000010100000000000000010000000000000000000000000000000a")).is_none());
    }

    // (macOS: plutil's own reading of lists it writes, compared)
    #[cfg(target_os = "macos")]
    #[test]
    fn what_plutil_gives_for_the_lists_it_writes() {
        let d = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-plist", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let docs = [
            r#"{"permissions":{"deny":["Read(./.env)","Read(~/sécret/**)","Read(**/日本.md)","Bash(rm:*)"],"ask":["Read(a\"b)"],"additionalDirectories":["/w/x"]}}"#,
            r#"{"permissions":{"deny":[]},"x":[1,-2,3.5,true,false,{"y":"z"}],"long":"0123456789012345678901234567890123456789"}"#,
            r#"{"a":{"b":{"c":["Read(😀)","tab\there"]}}}"#,
        ];
        for (k, doc) in docs.iter().enumerate() {
            let src = d.join(format!("{k}.json"));
            std::fs::write(&src, doc).unwrap();
            let plist = d.join(format!("{k}.plist"));
            let made = std::process::Command::new("/usr/bin/plutil").args(["-convert", "binary1", "-o"]).arg(&plist).arg(&src).status().unwrap();
            assert!(made.success(), "{doc}");
            let out = std::process::Command::new("/usr/bin/plutil").args(["-convert", "json", "-o", "-", "--"]).arg(&plist).output().unwrap();
            let theirs = crate::json::parse_settings(&out.stdout).unwrap();
            let ours = json(&std::fs::read(&plist).unwrap()).unwrap_or_else(|| panic!("{doc}"));
            for key in ["deny", "ask", "additionalDirectories"] {
                assert_eq!(crate::perms::all_lists(&ours, key), crate::perms::all_lists(&theirs, key), "{doc}");
            }
            assert!(same(&ours, &theirs), "{doc}: {ours} {theirs}");
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// The same values: numbers by value, a dictionary's keys in any order.
    #[cfg(target_os = "macos")]
    fn same(a: &Json, b: &Json) -> bool {
        match (a, b) {
            (Json::Num(_), Json::Num(_)) => a.num() == b.num(),
            (Json::Arr(x), Json::Arr(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
            (Json::Obj(x), Json::Obj(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.iter().any(|(l, w)| k == l && same(v, w))),
            _ => a == b,
        }
    }
}
