//! Directional static preflight of native synchronous v1 manifests.
//! The v1 extension mask assumes all ten features are available on the host.
use crate::input;
use std::ffi::OsStr;

const SIZE: usize = 152;
const MAGIC: u64 = 0x3154434F4F545441;
const CORE: u32 = 1;
const MESSAGE: u32 = 2;
const STATE: u32 = 4;
const HOTLOAD: u32 = 16;
const MIGRATION: u32 = 32;
const DURABLE: u32 = 64;
const PROXY: u32 = 128;
const SUPERVISION: u32 = 256;
const CAPABILITY: u32 = 512;
const KNOWN: u32 = 1023;

struct Manifest {
    extensions: u32,
    actor: u64,
    target: u64,
    layout: u64,
    capabilities: u64,
    snapshot: u64,
    reply: u64,
    count: u64,
    schema: u64,
    data: u64,
    control: u64,
}

impl Manifest {
    fn decode(bytes: &[u8]) -> Result<Self, &'static str> {
        let b: &[u8; SIZE] = bytes
            .try_into()
            .map_err(|_| "expected a 152-byte manifest")?;
        // Decode explicitly. No alignment assumptions or native struct casts.
        let u32_at = |i: usize| u32::from_ne_bytes(b[i..i + 4].try_into().unwrap());
        let u64_at = |i: usize| u64::from_ne_bytes(b[i..i + 8].try_into().unwrap());
        if u32_at(0) != 1
            || u32_at(4) != SIZE as u32
            || u32_at(12) != 0
            || u64_at(96) != MAGIC
            || u64_at(104) != 1
        {
            return Err("bad manifest or actor image header");
        }
        if u64_at(136) != 0 {
            return Err("unsupported actor flags");
        }
        let m = Self {
            extensions: u32_at(8),
            actor: u64_at(16),
            target: u64_at(24),
            layout: u64_at(32),
            capabilities: u64_at(40),
            snapshot: u64_at(48),
            reply: u64_at(56),
            count: u64_at(112),
            schema: u64_at(120),
            data: u64_at(128),
            control: u64_at(144),
        };
        let has = |bit| m.extensions & bit != 0;
        if !has(CORE)
            || m.extensions & !KNOWN != 0
            || m.actor == 0
            || m.target == 0
            || b[64..96].iter().all(|&x| x == 0)
            || (m.capabilities != 0 && !has(CAPABILITY))
        {
            return Err("invalid identity, capability or extension mask");
        }
        if m.count > 4096
            || has(STATE) != (m.count != 0)
            || has(STATE) != (m.schema != 0)
            || has(STATE) != (m.layout != 0)
            || has(MESSAGE) != (m.data != 0)
            || has(SUPERVISION) != (m.control != 0)
            || has(DURABLE) != (m.snapshot != 0)
            || has(DURABLE) != (m.reply != 0)
        {
            return Err("invalid state or protocol metadata");
        }
        if (has(HOTLOAD) && !has(SUPERVISION))
            || ((has(HOTLOAD) || has(DURABLE)) && !(has(STATE) && has(MESSAGE)))
            || (has(MIGRATION) && !has(HOTLOAD))
            || (has(PROXY) && !has(MESSAGE))
        {
            return Err("missing extension prerequisite");
        }
        Ok(m)
    }
}

fn compare(a: &Manifest, b: &Manifest) -> Result<(), &'static str> {
    if a.extensions & HOTLOAD == 0 {
        return Err("UNSUPPORTED: hotload disabled");
    }
    if b.capabilities & !a.capabilities != 0 {
        return Err("ESCALATION: additional capabilities");
    }
    if a.actor != b.actor || a.target != b.target || a.extensions != b.extensions {
        return Err("INCOMPATIBLE: actor, target or extensions");
    }
    if a.data != b.data || a.control != b.control || a.reply != b.reply {
        return Err("INCOMPATIBLE: DATA, CONTROL or reply");
    }
    if a.layout != b.layout
        || a.schema != b.schema
        || a.count != b.count
        || a.snapshot != b.snapshot
    {
        return Err(if a.extensions & MIGRATION == 0 {
            "INCOMPATIBLE: state changed without migration support"
        } else {
            "MIGRATION_REQUIRED: state changed"
        });
    }
    Ok(())
}

pub fn run(old: &OsStr, new: &OsStr) -> Result<bool, String> {
    let read = |path: &OsStr| {
        let bytes = input::open_file(path)
            .and_then(|f| input::bytes(f, SIZE))
            .map_err(|e| e.to_string())?;
        Manifest::decode(&bytes).map_err(String::from)
    };
    let a = read(old).map_err(|e| format!("baseline: {e}"))?;
    let b = read(new).map_err(|e| format!("candidate: {e}"))?;
    match compare(&a, &b) {
        Ok(()) => {
            println!("Actor ABI compatible");
            Ok(true)
        }
        Err(reason) => {
            println!("{reason}");
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> [u8; SIZE] {
        let mut b = [0u8; SIZE];
        b[0..4].copy_from_slice(&1u32.to_ne_bytes());
        b[4..8].copy_from_slice(&(SIZE as u32).to_ne_bytes());
        b[8..12].copy_from_slice(&KNOWN.to_ne_bytes());
        b[64] = 1;
        for i in [16, 24, 32, 40, 48, 56, 104, 112, 120, 128, 144] {
            b[i..i + 8].copy_from_slice(&1u64.to_ne_bytes());
        }
        b[96..104].copy_from_slice(&MAGIC.to_ne_bytes());
        b
    }

    #[test]
    fn direction_and_precedence() {
        let mut bytes = sample();
        let a = Manifest::decode(&bytes).unwrap();
        bytes[64] = 2;
        bytes[40..48].fill(0);
        let b = Manifest::decode(&bytes).unwrap();
        assert!(compare(&a, &b).is_ok());
        assert!(compare(&b, &a).unwrap_err().starts_with("ESCALATION"));
        bytes[48..56].copy_from_slice(&2u64.to_ne_bytes());
        let c = Manifest::decode(&bytes).unwrap();
        assert!(compare(&a, &c)
            .unwrap_err()
            .starts_with("MIGRATION_REQUIRED"));
        bytes[128..136].copy_from_slice(&2u64.to_ne_bytes());
        let d = Manifest::decode(&bytes).unwrap();
        assert!(compare(&a, &d).unwrap_err().starts_with("INCOMPATIBLE"));
    }

    #[test]
    fn malformed_inputs() {
        let bytes = sample();
        for i in 0..SIZE {
            assert!(Manifest::decode(&bytes[..i]).is_err());
        }
        assert!(Manifest::decode(&[0; SIZE + 1]).is_err());
        for i in [0, 4, 12, 64, 96, 104, 136] {
            let mut b = bytes;
            b[i] ^= 1;
            assert!(Manifest::decode(&b).is_err());
        }
    }
}
