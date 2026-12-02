//! A restricted reader of a class's method bodies (the `Code` attribute) and
//! an interpreter for the `BlockBehaviour.Properties` chain, so a block's
//! hardness, explosion resistance, sound and requires-tool can be read from the
//! jar without running it. This is not a JVM: only the constant pool and the
//! few instructions the chain uses are understood, and anything else stops the
//! scan, so the caller falls back to its guess.

use std::collections::HashMap;

/// What `BlockBehaviour.Properties.of().strength(..).sound(..)…` said.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Properties {
    pub hardness: Option<f32>,
    pub explosion_resistance: Option<f32>,
    /// The `SoundType` field name, e.g. `STONE`.
    pub sound: Option<String>,
    pub requires_tool: Option<bool>,
}

impl Properties {
    /// A vanilla block whose sounds stand in for the `SoundType` field, for a
    /// block declaration's `sounds`.
    pub fn sound_block(&self) -> Option<&'static str> {
        let s = self.sound.as_deref()?;
        Some(match s {
            "STONE" | "DEEPSLATE" => "minecraft:stone",
            "WOOD" => "minecraft:oak_planks",
            "GRASS" => "minecraft:grass_block",
            "METAL" => "minecraft:iron_block",
            "SAND" => "minecraft:sand",
            "GLASS" => "minecraft:glass",
            "GRAVEL" => "minecraft:gravel",
            "SNOW" => "minecraft:snow_block",
            "WOOL" => "minecraft:white_wool",
            "AMETHYST" => "minecraft:amethyst_block",
            "MUD" => "minecraft:mud",
            "POWDER_SNOW" => "minecraft:powder_snow",
            "SHROOMLIGHT" => "minecraft:shroomlight",
            "CROP" => "minecraft:wheat",
            _ => return None,
        })
    }
}

const TAG_UTF8: u8 = 1;
const TAG_FLOAT: u8 = 4;
const TAG_CLASS: u8 = 7;
const TAG_STRING: u8 = 8;
const TAG_FIELDREF: u8 = 9;
const TAG_METHODREF: u8 = 10;
const TAG_NAMETYPE: u8 = 12;
const TAG_METHOD_HANDLE: u8 = 15;
const TAG_INVOKE_DYNAMIC: u8 = 18;

/// The constant-pool entries the interpreter reads, by index.
#[derive(Default)]
struct Pool {
    utf8: HashMap<usize, String>,
    float: HashMap<usize, f32>,
    class: HashMap<usize, usize>,
    field: HashMap<usize, (usize, usize)>,
    method: HashMap<usize, (usize, usize)>,
    nametype: HashMap<usize, (usize, usize)>,
    string: HashMap<usize, usize>,
    handle: HashMap<usize, (u8, usize)>,
    invokedynamic: HashMap<usize, usize>,
}

impl Pool {
    fn method(&self, idx: usize) -> Option<(String, String, String)> {
        let (class_idx, nt) = self.method.get(&idx)?;
        let (name_idx, desc_idx) = self.nametype.get(nt)?;
        Some((
            self.utf8.get(self.class.get(class_idx)?)?.clone(),
            self.utf8.get(name_idx)?.clone(),
            self.utf8.get(desc_idx)?.clone(),
        ))
    }

    fn field(&self, idx: usize) -> Option<(String, String, String)> {
        let (class_idx, nt) = self.field.get(&idx)?;
        let (name_idx, desc_idx) = self.nametype.get(nt)?;
        Some((
            self.utf8.get(self.class.get(class_idx)?)?.clone(),
            self.utf8.get(name_idx)?.clone(),
            self.utf8.get(desc_idx)?.clone(),
        ))
    }

    fn string(&self, idx: usize) -> Option<&str> {
        self.utf8.get(self.string.get(&idx)?).map(String::as_str)
    }

    /// The method a MethodHandle names, when it points at a method reference.
    fn handle_method(&self, idx: usize) -> Option<(String, String, String)> {
        let (_, reference) = self.handle.get(&idx)?;
        self.method(*reference)
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn u1(&mut self) -> Option<u8> {
        let b = *self.bytes.get(self.at)?;
        self.at += 1;
        Some(b)
    }
    fn u2(&mut self) -> Option<u16> {
        let b = self.bytes.get(self.at..self.at + 2)?;
        self.at += 2;
        Some(u16::from_be_bytes([b[0], b[1]]))
    }
    fn u4(&mut self) -> Option<u32> {
        let b = self.bytes.get(self.at..self.at + 4)?;
        self.at += 4;
        Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn skip(&mut self, n: usize) -> Option<()> {
        self.bytes.get(self.at..self.at + n)?;
        self.at += n;
        Some(())
    }
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let b = self.bytes.get(self.at..self.at + n)?;
        self.at += n;
        Some(b)
    }
}

fn parse_pool(r: &mut Reader) -> Option<Pool> {
    let count = r.u2()? as usize;
    let mut pool = Pool::default();
    let mut i = 1;
    while i < count {
        let tag = r.u1()?;
        match tag {
            TAG_UTF8 => {
                let len = r.u2()? as usize;
                let s = r.take(len)?;
                pool.utf8.insert(i, String::from_utf8_lossy(s).into_owned());
            }
            3 => r.skip(4)?, // Integer (unused)
            TAG_FLOAT => {
                pool.float.insert(i, f32::from_bits(r.u4()?));
            }
            5 | 6 => {
                r.skip(8)?;
                i += 1;
            }
            TAG_CLASS => {
                pool.class.insert(i, r.u2()? as usize);
            }
            8 => {
                pool.string.insert(i, r.u2()? as usize);
            }
            TAG_FIELDREF | 11 => {
                let c = r.u2()? as usize;
                let nt = r.u2()? as usize;
                pool.field.insert(i, (c, nt));
            }
            TAG_METHODREF => {
                let c = r.u2()? as usize;
                let nt = r.u2()? as usize;
                pool.method.insert(i, (c, nt));
            }
            TAG_NAMETYPE => {
                let n = r.u2()? as usize;
                let d = r.u2()? as usize;
                pool.nametype.insert(i, (n, d));
            }
            TAG_METHOD_HANDLE => {
                let kind = r.u1()?;
                let reference = r.u2()? as usize;
                pool.handle.insert(i, (kind, reference));
            }
            16 | 19 | 20 => r.skip(2)?,
            17 => r.skip(4)?, // Dynamic
            TAG_INVOKE_DYNAMIC => {
                let bootstrap = r.u2()? as usize;
                r.skip(2)?; // name and type
                pool.invokedynamic.insert(i, bootstrap);
            }
            _ => return None,
        }
        i += 1;
    }
    Some(pool)
}

struct Method {
    name: String,
    code: Vec<u8>,
}

fn methods(r: &mut Reader, pool: &Pool) -> Option<Vec<Method>> {
    let n = r.u2()? as usize;
    let mut out = Vec::new();
    for _ in 0..n {
        r.skip(2)?; // access flags
        let name_idx = r.u2()? as usize;
        let name = pool.utf8.get(&name_idx)?.clone();
        r.skip(2)?; // descriptor
        let attributes = r.u2()? as usize;
        for _ in 0..attributes {
            let attr_name = r.u2()? as usize;
            let len = r.u4()? as usize;
            if pool.utf8.get(&attr_name).map(String::as_str) == Some("Code") {
                let code_start = r.at;
                r.skip(2)?; // max_stack
                r.skip(2)?; // max_locals
                let code_len = r.u4()? as usize;
                let code = r.take(code_len)?.to_vec();
                out.push(Method {
                    name: name.clone(),
                    code,
                });
                r.at = code_start + len;
            } else {
                r.skip(len)?;
            }
        }
    }
    Some(out)
}

/// The instruction length, `None` for an unknown or variable-length one.
fn len(op: u8) -> Option<usize> {
    Some(match op {
        0x00..=0x0F => 1,
        0x10 => 2,
        0x11 => 3,
        0x12 => 2,
        0x13 | 0x14 => 3,
        0x15..=0x19 => 2,
        0x1A..=0x35 => 1,
        0x36..=0x3A => 2,
        0x3B..=0x53 => 1,
        0x54..=0x83 => 1,
        0x84 => 3,
        0x85..=0x93 => 1,
        0x94..=0xA6 => 3,
        0xA7 | 0xA8 => 3,
        0xA9 => 2,
        0xAA | 0xAB => return None,
        0xAC..=0xB1 => 1,
        0xB2..=0xB8 => 3,
        0xB9 | 0xBA => 5,
        0xBB => 3,
        0xBC => 2,
        0xBD => 3,
        0xBE..=0xC3 => 1,
        0xC4 => return None,
        0xC5 => 4,
        0xC6 | 0xC7 => 3,
        0xC8 | 0xC9 => 5,
        _ => return None,
    })
}

fn u2(code: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_be_bytes([*code.get(at)?, *code.get(at + 1)?]) as usize)
}

enum Operand {
    Float(f32),
    Sound(String),
}

fn is_properties_owner(owner: &str) -> bool {
    owner.contains("BlockBehaviour$Properties")
}

fn method_properties(m: &Method, pool: &Pool) -> Option<Properties> {
    let mut props = Properties::default();
    let mut stack: Vec<Operand> = Vec::new();
    let mut at = 0;
    while at < m.code.len() {
        let op = m.code[at];
        match op {
            0x12 => {
                // ldc: 1-byte constant-pool index
                if let Some(&idx) = m.code.get(at + 1) {
                    if let Some(f) = pool.float.get(&(idx as usize)) {
                        stack.push(Operand::Float(*f));
                    }
                }
                at += 2;
            }
            0x13 => {
                // ldc_w: 2-byte index
                if let Some(idx) = u2(&m.code, at + 1) {
                    if let Some(f) = pool.float.get(&idx) {
                        stack.push(Operand::Float(*f));
                    }
                }
                at += 3;
            }
            0x0B | 0x0C | 0x0D => {
                // fconst_0 / fconst_1 / fconst_2
                stack.push(Operand::Float((op - 0x0B) as f32));
                at += 1;
            }
            0xB2 => {
                // getstatic
                if let Some(idx) = u2(&m.code, at + 1) {
                    if let Some((owner, name, _)) = pool.field(idx)
                        && owner.contains("SoundType")
                    {
                        stack.push(Operand::Sound(name));
                    }
                }
                at += 3;
            }
            0xB6 | 0xB7 => {
                // invokevirtual / invokespecial
                if let Some(idx) = u2(&m.code, at + 1) {
                    if let Some((owner, name, _)) = pool.method(idx)
                        && is_properties_owner(&owner)
                    {
                        match name.as_str() {
                            "strength" => {
                                let b = stack.pop();
                                let a = stack.pop();
                                if let (Some(Operand::Float(h)), Some(Operand::Float(r))) = (a, b) {
                                    props.hardness = Some(h);
                                    props.explosion_resistance = Some(r);
                                }
                            }
                            "sound" => {
                                if let Some(Operand::Sound(s)) = stack.pop() {
                                    props.sound = Some(s);
                                }
                            }
                            "requiresCorrectToolForDrops" => props.requires_tool = Some(true),
                            _ => {}
                        }
                    }
                }
                at += 3;
            }
            _ => {
                let Some(n) = len(op) else {
                    break;
                };
                at += n;
            }
        }
    }
    let any = props.hardness.is_some()
        || props.explosion_resistance.is_some()
        || props.sound.is_some()
        || props.requires_tool.is_some();
    any.then_some(props)
}

/// A parsed class: its constant pool, methods and bootstrap-method arguments.
struct Class {
    pool: Pool,
    methods: Vec<Method>,
    /// Each bootstrap method's arguments, as MethodHandle indices.
    bootstraps: Vec<Vec<usize>>,
}

fn parse(bytes: &[u8]) -> Option<Class> {
    let mut r = Reader { bytes, at: 0 };
    if r.u4()? != 0xCAFE_BABE {
        return None;
    }
    r.skip(4)?;
    let pool = parse_pool(&mut r)?;
    r.skip(2)?; // access flags
    r.skip(2)?; // this class
    r.skip(2)?; // super class
    let interfaces = r.u2()? as usize;
    r.skip(interfaces * 2)?;
    // Fields.
    let fields = r.u2()? as usize;
    for _ in 0..fields {
        r.skip(6)?;
        let attrs = r.u2()? as usize;
        for _ in 0..attrs {
            r.skip(2)?;
            let len = r.u4()? as usize;
            r.skip(len)?;
        }
    }
    let methods = methods(&mut r, &pool)?;
    // Class attributes: read the BootstrapMethods table.
    let attrs = r.u2()? as usize;
    let mut bootstraps = Vec::new();
    for _ in 0..attrs {
        let name_idx = r.u2()? as usize;
        let len = r.u4()? as usize;
        if pool.utf8.get(&name_idx).map(String::as_str) == Some("BootstrapMethods") {
            let start = r.at;
            let n = r.u2()? as usize;
            for _ in 0..n {
                r.skip(2)?; // bootstrap method reference
                let argn = r.u2()? as usize;
                let mut args = Vec::with_capacity(argn);
                for _ in 0..argn {
                    args.push(r.u2()? as usize);
                }
                bootstraps.push(args);
            }
            r.at = start + len;
        } else {
            r.skip(len)?;
        }
    }
    Some(Class {
        pool,
        methods,
        bootstraps,
    })
}

/// The `BlockBehaviour.Properties` chains of a class file.
pub fn class_properties(bytes: &[u8]) -> Vec<Properties> {
    let Some(c) = parse(bytes) else {
        return Vec::new();
    };
    c.methods
        .iter()
        .filter_map(|m| method_properties(m, &c.pool))
        .collect()
}

/// Scans forward from `at` for an `invokedynamic` whose lambda method carries a
/// `BlockBehaviour.Properties` chain, and returns that chain.
fn lambda_props(c: &Class, code: &[u8], mut at: usize) -> Option<Properties> {
    while at < code.len() {
        let op = code[at];
        match op {
            0xBA => {
                // invokedynamic
                let idx = u2(code, at + 1)?;
                let bootstrap = *c.pool.invokedynamic.get(&idx)?;
                let args = c.bootstraps.get(bootstrap)?;
                // LambdaMetafactory's arguments: [samMethodType, implMethod, instantiatedMethodType].
                let impl_handle = *args.get(1)?;
                let (_, name, _) = c.pool.handle_method(impl_handle)?;
                let method = c.methods.iter().find(|m| m.name == name)?;
                return method_properties(method, &c.pool);
            }
            _ => {
                let n = len(op)?;
                at += n;
            }
        }
    }
    None
}

/// Block registrations: a `LDC "id"` followed by an `invokedynamic` whose lambda
/// builds a `BlockBehaviour.Properties` chain. `(block id, properties)` per hit.
pub fn block_registrations(bytes: &[u8]) -> Vec<(String, Properties)> {
    let Some(c) = parse(bytes) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for m in &c.methods {
        let mut at = 0;
        while at < m.code.len() {
            let op = m.code[at];
            match op {
                0x12 => {
                    // ldc: 1-byte constant-pool index
                    if let Some(&idx) = m.code.get(at + 1) {
                        if let Some(id) = c.pool.string(idx as usize) {
                            if let Some(p) = lambda_props(&c, &m.code, at + 2) {
                                out.push((id.to_owned(), p));
                            }
                        }
                    }
                    at += 2;
                }
                0x13 => {
                    // ldc_w: 2-byte index
                    if let Some(idx) = u2(&m.code, at + 1) {
                        if let Some(id) = c.pool.string(idx) {
                            if let Some(p) = lambda_props(&c, &m.code, at + 3) {
                                out.push((id.to_owned(), p));
                            }
                        }
                    }
                    at += 3;
                }
                _ => {
                    let Some(n) = len(op) else {
                        break;
                    };
                    at += n;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_properties_chain() {
        let props = class_properties(&fake_class());
        assert_eq!(props.len(), 1, "{props:?}");
        let p = &props[0];
        assert_eq!(p.hardness, Some(2.0));
        assert_eq!(p.explosion_resistance, Some(3.0));
        assert_eq!(p.sound.as_deref(), Some("STONE"));
        assert_eq!(p.requires_tool, Some(true));
    }

    #[test]
    fn malformed_class_files_do_not_panic() {
        for bytes in [
            &b""[..],
            &b"\xca\xfe\xba\xbe"[..],
            &[0u8; 32],
            &[0xffu8; 64],
            b"\xca\xfe\xba\xbe\x00\x00\x00\x61\x00\x01",
            b"\xca\xfe\xba\xbe\x00\x00\x00\x61\x00\x14\x01",
        ] {
            let _ = class_properties(bytes);
        }
    }

    // Builds a class with one method whose Code does:
    //   invokestatic of(); fconst_2; ldc_w 3.0f; invokevirtual strength;
    //   getstatic SoundType.STONE; invokevirtual sound;
    //   invokevirtual requiresCorrectToolForDrops; return
    fn fake_class() -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&0xCAFEBABEu32.to_be_bytes());
        out.extend_from_slice(&[0, 0, 0, 61]);
        out.extend_from_slice(&28u16.to_be_bytes()); // constant pool count
        let utf8 = |s: &str| {
            let mut v = vec![1u8];
            v.extend_from_slice(&(s.len() as u16).to_be_bytes());
            v.extend_from_slice(s.as_bytes());
            v
        };
        // Pool indices (UTF-8 first, then refs):
        // 1..=14 UTF-8, 15 float 3.0, 16 class, 17..=24 nametype/methodref, 25 class, 26 nametype, 27 fieldref
        for s in [
            "Code",
            "lambda$",
            "of",
            "()Lx/BlockBehaviour$Properties;",
            "x/BlockBehaviour$Properties",
            "strength",
            "(FF)Lx/BlockBehaviour$Properties;",
            "sound",
            "(Lx/SoundType;)Lx/BlockBehaviour$Properties;",
            "requiresCorrectToolForDrops",
            "()Lx/BlockBehaviour$Properties;",
            "x/SoundType",
            "STONE",
            "Lx/SoundType;",
        ] {
            out.extend_from_slice(&utf8(s));
        }
        // 15: float 3.0
        out.push(TAG_FLOAT);
        out.extend_from_slice(&3.0f32.to_bits().to_be_bytes());
        // 16: class -> utf8 5
        out.push(TAG_CLASS);
        out.extend_from_slice(&5u16.to_be_bytes());
        // 17: nametype (3, 4); 18: methodref (16, 17)
        out.push(TAG_NAMETYPE);
        out.extend_from_slice(&3u16.to_be_bytes());
        out.extend_from_slice(&4u16.to_be_bytes());
        out.push(TAG_METHODREF);
        out.extend_from_slice(&16u16.to_be_bytes());
        out.extend_from_slice(&17u16.to_be_bytes());
        // 19: nametype (6, 7); 20: methodref (16, 19)
        out.push(TAG_NAMETYPE);
        out.extend_from_slice(&6u16.to_be_bytes());
        out.extend_from_slice(&7u16.to_be_bytes());
        out.push(TAG_METHODREF);
        out.extend_from_slice(&16u16.to_be_bytes());
        out.extend_from_slice(&19u16.to_be_bytes());
        // 21: nametype (8, 9); 22: methodref (16, 21)
        out.push(TAG_NAMETYPE);
        out.extend_from_slice(&8u16.to_be_bytes());
        out.extend_from_slice(&9u16.to_be_bytes());
        out.push(TAG_METHODREF);
        out.extend_from_slice(&16u16.to_be_bytes());
        out.extend_from_slice(&21u16.to_be_bytes());
        // 23: nametype (10, 11); 24: methodref (16, 23)
        out.push(TAG_NAMETYPE);
        out.extend_from_slice(&10u16.to_be_bytes());
        out.extend_from_slice(&11u16.to_be_bytes());
        out.push(TAG_METHODREF);
        out.extend_from_slice(&16u16.to_be_bytes());
        out.extend_from_slice(&23u16.to_be_bytes());
        // 25: class -> utf8 12; 26: nametype (13, 14); 27: fieldref (25, 26)
        out.push(TAG_CLASS);
        out.extend_from_slice(&12u16.to_be_bytes());
        out.push(TAG_NAMETYPE);
        out.extend_from_slice(&13u16.to_be_bytes());
        out.extend_from_slice(&14u16.to_be_bytes());
        out.push(TAG_FIELDREF);
        out.extend_from_slice(&25u16.to_be_bytes());
        out.extend_from_slice(&26u16.to_be_bytes());
        // Class header
        out.extend_from_slice(&0x0021u16.to_be_bytes()); // public super
        out.extend_from_slice(&0u16.to_be_bytes());
        out.extend_from_slice(&0u16.to_be_bytes());
        out.extend_from_slice(&0u16.to_be_bytes()); // interfaces
        out.extend_from_slice(&0u16.to_be_bytes()); // fields
        out.extend_from_slice(&1u16.to_be_bytes()); // one method
        out.extend_from_slice(&0x1008u16.to_be_bytes()); // static synthetic
        out.extend_from_slice(&2u16.to_be_bytes()); // name "lambda$"
        out.extend_from_slice(&4u16.to_be_bytes()); // descriptor
        out.extend_from_slice(&1u16.to_be_bytes()); // one attribute
        out.extend_from_slice(&1u16.to_be_bytes()); // "Code"
        let code = vec![
            0xB8, 0, 18, // invokestatic of
            0x0D, // fconst_2
            0x13, 0, 15, // ldc_w 3.0
            0xB6, 0, 20, // invokevirtual strength
            0xB2, 0, 27, // getstatic SoundType.STONE
            0xB6, 0, 22, // invokevirtual sound
            0xB6, 0, 24, // invokevirtual requiresCorrectToolForDrops
            0xB1, // return
        ];
        let code_len = code.len() as u32;
        let attr_len = 2 + 2 + 4 + code_len + 2 + 2;
        out.extend_from_slice(&attr_len.to_be_bytes());
        out.extend_from_slice(&1u16.to_be_bytes()); // max_stack
        out.extend_from_slice(&1u16.to_be_bytes()); // max_locals
        out.extend_from_slice(&code_len.to_be_bytes());
        out.extend_from_slice(&code);
        out.extend_from_slice(&0u16.to_be_bytes()); // exception table length
        out.extend_from_slice(&0u16.to_be_bytes()); // code attributes count
        out.extend_from_slice(&0u16.to_be_bytes()); // class attributes count
        out
    }
}
