//! Reader for .NET BinaryFormatter streams (MS-NRBF), enough to recover the
//! Paint.NET document graph. No .NET type is instantiated: the stream is treated
//! as data and turned into a small generic object graph.

use std::collections::HashMap;

pub type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Debug)]
pub enum Val {
    Null,
    /// Forward or back reference to an object id that may not be parsed yet.
    Ref(i32),
    Str(String),
    Bool(bool),
    Int(i64),
    Real(f64),
    Bytes(Vec<u8>),
    Obj(usize),
    Arr(Vec<Val>),
}

impl Val {
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Val::Int(v) => Some(*v),
            Val::Bool(b) => Some(*b as i64),
            Val::Real(f) => Some(*f as i64),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Val::Bool(b) => Some(*b),
            Val::Int(v) => Some(*v != 0),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Val::Str(s) => Some(s),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Obj {
    pub class: String,
    pub members: Vec<(String, Val)>,
}

impl Obj {
    pub fn get(&self, name: &str) -> Option<&Val> {
        self.members.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }

    pub fn find(&self, names: &[&str]) -> Option<&Val> {
        names.iter().find_map(|n| self.get(n))
    }

    pub fn int(&self, names: &[&str]) -> Option<i64> {
        self.find(names).and_then(|v| v.as_i64())
    }

    pub fn boolean(&self, names: &[&str]) -> Option<bool> {
        self.find(names).and_then(|v| v.as_bool())
    }

    pub fn string(&self, names: &[&str]) -> Option<&str> {
        self.find(names).and_then(|v| v.as_str())
    }

    pub fn short_class(&self) -> &str {
        self.class.rsplit('.').next().unwrap_or(&self.class)
    }
}

pub struct Graph {
    pub objects: Vec<Obj>,
    pub ids: HashMap<i32, Val>,
    pub root: Val,
    /// Bytes of the stream consumed up to and including MessageEnd. Anything
    /// after this is not part of the object graph (deferred pixel blocks, for .pdn).
    pub consumed: usize,
}

impl Graph {
    pub fn resolve(&self, val: &Val) -> Option<&Obj> {
        let mut cur = val;
        for _ in 0..16 {
            match cur {
                Val::Obj(i) => return self.objects.get(*i),
                Val::Ref(id) => cur = self.ids.get(id)?,
                _ => return None,
            }
        }
        None
    }

    pub fn array<'a>(&'a self, val: &'a Val) -> Option<&'a [Val]> {
        let mut cur: &'a Val = val;
        for _ in 0..16 {
            match cur {
                Val::Arr(a) => return Some(a),
                Val::Ref(id) => cur = self.ids.get(id)?,
                _ => return None,
            }
        }
        None
    }

    pub fn root_object(&self) -> Option<&Obj> {
        self.resolve(&self.root)
    }
}

// ---------------------------------------------------------------------------
// Byte reader

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Reader { bytes, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        if self.remaining() < n {
            return Err(format!(
                "truncated stream: wanted {n} bytes, {} left",
                self.remaining()
            ));
        }
        let s = &self.bytes[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn i16(&mut self) -> Result<i16> {
        Ok(i16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }

    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }

    fn i32(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn i64(&mut self) -> Result<i64> {
        Ok(i64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }

    fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }

    fn f32(&mut self) -> Result<f32> {
        Ok(f32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn f64(&mut self) -> Result<f64> {
        Ok(f64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }

    /// MS-NRBF strings are length-prefixed with a 7-bit encoded int.
    fn string(&mut self) -> Result<String> {
        let mut len = 0usize;
        let mut shift = 0;
        loop {
            let b = self.u8()?;
            len |= ((b & 0x7f) as usize) << shift;
            if b & 0x80 == 0 {
                break;
            }
            shift += 7;
            if shift > 28 {
                return Err("string length prefix is too long".into());
            }
        }
        if len > 64 * 1024 * 1024 {
            return Err(format!("implausible string length {len}"));
        }
        let raw = self.take(len)?;
        Ok(String::from_utf8_lossy(raw).into_owned())
    }
}

// ---------------------------------------------------------------------------
// Parser

#[derive(Clone)]
struct TypeInfo {
    bin: u8,
    prim: u8,
}

#[derive(Clone)]
struct ClassDef {
    name: String,
    members: Vec<String>,
    types: Vec<TypeInfo>,
}

pub fn parse(bytes: &[u8]) -> Result<Graph> {
    let mut parser = Parser {
        r: Reader::new(bytes),
        objects: Vec::new(),
        ids: HashMap::new(),
        classes: HashMap::new(),
        root: Val::Null,
    };
    parser.stream()?;
    Ok(Graph {
        objects: parser.objects,
        ids: parser.ids,
        root: parser.root,
        consumed: parser.r.pos,
    })
}

struct Parser<'a> {
    r: Reader<'a>,
    objects: Vec<Obj>,
    ids: HashMap<i32, Val>,
    classes: HashMap<i32, ClassDef>,
    root: Val,
}

impl<'a> Parser<'a> {
    fn stream(&mut self) -> Result<()> {
        let record = self.r.u8()?;
        if record != 0 {
            return Err(format!(
                "not a BinaryFormatter stream (first record is {record})"
            ));
        }
        let root_id = self.r.i32()?;
        let _header_id = self.r.i32()?;
        let major = self.r.i32()?;
        let _minor = self.r.i32()?;
        if !(1..=4).contains(&major) {
            return Err(format!("unsupported BinaryFormatter version {major}"));
        }

        let mut first_object: Option<Val> = None;
        while self.r.remaining() > 0 {
            let t = self.r.u8()?;
            if t == 11 {
                break;
            }
            let val = self.parse_record(t)?;
            if first_object.is_none() && matches!(val, Val::Obj(_)) {
                first_object = Some(val);
            }
        }

        self.root = self
            .ids
            .get(&root_id)
            .cloned()
            .or(first_object)
            .ok_or_else(|| "the stream contains no document object".to_string())?;
        Ok(())
    }

    fn push_object(&mut self, class: String, members: Vec<(String, Val)>) -> Val {
        self.objects.push(Obj { class, members });
        Val::Obj(self.objects.len() - 1)
    }

    /// MS-NRBF PrimitiveTypeEnumeration. Note the gap: 4 is unused, so Decimal
    /// starts at 5 and Int32 is 8 — off-by-one tables silently misparse .pdn files.
    fn read_prim(&mut self, prim: u8) -> Result<Val> {
        Ok(match prim {
            1 => Val::Bool(self.r.u8()? != 0),
            2 => Val::Int(self.r.u8()? as i64),
            3 => {
                let _ = self.r.u8()?;
                Val::Null
            }
            5 => {
                let s = self.r.string()?;
                Val::Real(s.parse().unwrap_or(0.0))
            }
            6 => Val::Real(self.r.f64()?),
            7 => Val::Int(self.r.i16()? as i64),
            8 => Val::Int(self.r.i32()? as i64),
            9 => Val::Int(self.r.i64()?),
            10 => Val::Int(self.r.u8()? as i8 as i64),
            11 => Val::Real(self.r.f32()? as f64),
            12 | 13 => {
                let _ = self.r.i64()?;
                Val::Null
            }
            14 => Val::Int(self.r.u16()? as i64),
            15 => Val::Int(self.r.u32()? as i64),
            16 => Val::Int(self.r.u64()? as i64),
            17 => Val::Null,
            18 => Val::Str(self.r.string()?),
            other => return Err(format!("unknown primitive type {other}")),
        })
    }

    fn read_class_info(&mut self) -> Result<(i32, ClassDef)> {
        let object_id = self.r.i32()?;
        let name = self.r.string()?;
        let count = self.r.i32()?;
        if !(0..=4096).contains(&count) {
            return Err(format!("class {name} declares {count} members"));
        }
        let mut members = Vec::with_capacity(count as usize);
        for _ in 0..count {
            members.push(self.r.string()?);
        }
        Ok((
            object_id,
            ClassDef {
                name,
                members,
                types: Vec::new(),
            },
        ))
    }

    fn read_member_types(&mut self, def: &mut ClassDef) -> Result<()> {
        let count = def.members.len();
        let mut bins = Vec::with_capacity(count);
        for _ in 0..count {
            bins.push(self.r.u8()?);
        }
        let mut types = Vec::with_capacity(count);
        for bin in bins {
            let mut info = TypeInfo { bin, prim: 0 };
            match bin {
                0 | 7 => info.prim = self.r.u8()?,
                3 => {
                    // SystemClass resolves from mscorlib, so only the type name.
                    let _type_name = self.r.string()?;
                }
                4 => {
                    // ClassTypeInfo: type name plus the id of its BinaryLibrary.
                    let _type_name = self.r.string()?;
                    let _library = self.r.i32()?;
                }
                _ => {}
            }
            types.push(info);
        }
        if std::env::var_os("BRUSHWORKS_NRBF_TRACE").is_some() {
            eprintln!(
                "  members {:?} types {:?}",
                def.members,
                types.iter().map(|t| (t.bin, t.prim)).collect::<Vec<_>>()
            );
        }
        def.types = types;
        Ok(())
    }

    fn read_typed(&mut self, info: &TypeInfo) -> Result<Val> {
        if info.bin == 0 {
            return self.read_prim(info.prim);
        }
        // Everything else — including String members — is written as a record by
        // .NET's BinaryFormatter (strings arrive as BinaryObjectString records).
        loop {
            let t = self.r.u8()?;
            if t == 12 {
                // A BinaryLibrary can precede the actual member value.
                let _id = self.r.i32()?;
                let _name = self.r.string()?;
                continue;
            }
            return self.parse_record(t);
        }
    }

    fn read_values(&mut self, def: &ClassDef) -> Result<Vec<Val>> {
        let mut values = Vec::with_capacity(def.members.len());
        for i in 0..def.members.len() {
            let info = def
                .types
                .get(i)
                .cloned()
                .unwrap_or(TypeInfo { bin: 2, prim: 0 });
            values.push(self.read_typed(&info)?);
        }
        Ok(values)
    }

    fn finish_class(&mut self, object_id: i32, def: ClassDef, values: Vec<Val>) -> Result<Val> {
        if std::env::var_os("BRUSHWORKS_NRBF_TRACE").is_some() {
            eprintln!("  class {} id {object_id}", def.name);
        }
        let members = def.members.iter().cloned().zip(values).collect::<Vec<_>>();
        let obj = self.push_object(def.name, members);
        self.ids.insert(object_id, obj.clone());
        Ok(obj)
    }

    fn read_object_elements(&mut self, count: usize) -> Result<Vec<Val>> {
        let mut out = Vec::with_capacity(count);
        while out.len() < count {
            let t = self.r.u8()?;
            match t {
                13 => {
                    let n = self.r.u8()? as usize;
                    for _ in 0..n.min(count) {
                        out.push(Val::Null);
                    }
                }
                14 => {
                    let n = self.r.i32()?.clamp(0, count as i32) as usize;
                    for _ in 0..n {
                        out.push(Val::Null);
                    }
                }
                _ => out.push(self.parse_record(t)?),
            }
        }
        out.truncate(count);
        Ok(out)
    }

    fn parse_record(&mut self, t: u8) -> Result<Val> {
        if std::env::var_os("BRUSHWORKS_NRBF_TRACE").is_some() {
            eprintln!("record {t} at offset {}", self.r.pos - 1);
        }
        match t {
            1 => {
                let object_id = self.r.i32()?;
                let metadata_id = self.r.i32()?;
                let def = self
                    .classes
                    .get(&metadata_id)
                    .cloned()
                    .ok_or_else(|| format!("ClassWithId refers to unknown metadata {metadata_id}"))?;
                let values = self.read_values(&def)?;
                self.finish_class(object_id, def, values)
            }
            2 => {
                let (object_id, mut def) = self.read_class_info()?;
                def.types = vec![TypeInfo { bin: 2, prim: 0 }; def.members.len()];
                self.classes.insert(object_id, def.clone());
                let values = self.read_values(&def)?;
                self.finish_class(object_id, def, values)
            }
            3 => {
                let (object_id, mut def) = self.read_class_info()?;
                let _library = self.r.i32()?;
                def.types = vec![TypeInfo { bin: 2, prim: 0 }; def.members.len()];
                self.classes.insert(object_id, def.clone());
                let values = self.read_values(&def)?;
                self.finish_class(object_id, def, values)
            }
            4 => {
                let (object_id, mut def) = self.read_class_info()?;
                self.read_member_types(&mut def)?;
                self.classes.insert(object_id, def.clone());
                let values = self.read_values(&def)?;
                self.finish_class(object_id, def, values)
            }
            5 => {
                let (object_id, mut def) = self.read_class_info()?;
                self.read_member_types(&mut def)?;
                let _library = self.r.i32()?;
                self.classes.insert(object_id, def.clone());
                let values = self.read_values(&def)?;
                self.finish_class(object_id, def, values)
            }
            6 => {
                let id = self.r.i32()?;
                let s = self.r.string()?;
                let val = Val::Str(s);
                self.ids.insert(id, val.clone());
                Ok(val)
            }
            7 => self.binary_array(),
            8 => {
                let prim = self.r.u8()?;
                self.read_prim(prim)
            }
            9 => {
                let id = self.r.i32()?;
                Ok(Val::Ref(id))
            }
            10 | 11 => Ok(Val::Null),
            12 => {
                let id = self.r.i32()?;
                let name = self.r.string()?;
                self.ids.insert(id, Val::Str(name));
                Ok(Val::Null)
            }
            13 => {
                let n = self.r.u8()?;
                Ok(Val::Arr(vec![Val::Null; n as usize]))
            }
            14 => {
                let n = self.r.i32()?.clamp(0, 1_000_000) as usize;
                Ok(Val::Arr(vec![Val::Null; n]))
            }
            15 => {
                let id = self.r.i32()?;
                let len = self.i32_len()?;
                let prim = self.r.u8()?;
                let val = self.prim_array(prim, len)?;
                self.ids.insert(id, val.clone());
                Ok(val)
            }
            16 => {
                let id = self.r.i32()?;
                let len = self.i32_len()?;
                let arr = self.read_object_elements(len)?;
                let val = Val::Arr(arr);
                self.ids.insert(id, val.clone());
                Ok(val)
            }
            17 => {
                let id = self.r.i32()?;
                let len = self.i32_len()?;
                let mut arr = Vec::with_capacity(len);
                for _ in 0..len {
                    arr.push(Val::Str(self.r.string()?));
                }
                let val = Val::Arr(arr);
                self.ids.insert(id, val.clone());
                Ok(val)
            }
            other => Err(format!(
                "unsupported BinaryFormatter record {other} at offset {}",
                self.r.pos - 1
            )),
        }
    }

    fn i32_len(&mut self) -> Result<usize> {
        let n = self.r.i32()?;
        if !(0..=16_000_000).contains(&n) {
            return Err(format!("implausible array length {n}"));
        }
        Ok(n as usize)
    }

    fn prim_array(&mut self, prim: u8, len: usize) -> Result<Val> {
        if prim == 2 {
            return Ok(Val::Bytes(self.r.take(len)?.to_vec()));
        }
        let mut arr = Vec::with_capacity(len);
        for _ in 0..len {
            arr.push(self.read_prim(prim)?);
        }
        Ok(Val::Arr(arr))
    }

    fn binary_array(&mut self) -> Result<Val> {
        let id = self.r.i32()?;
        let array_type = self.r.u8()?;
        let rank = self.r.i32()?;
        if !(0..=4).contains(&rank) {
            return Err(format!("unsupported array rank {rank}"));
        }
        let mut count = 1usize;
        for _ in 0..rank {
            let n = self.r.i32()?;
            if n < 0 {
                return Err("negative array length".into());
            }
            count = count.saturating_mul(n as usize);
        }
        if array_type >= 3 {
            for _ in 0..rank {
                let _lower = self.r.i32()?;
            }
        }
        let elem = self.r.u8()?;
        let mut prim = 0u8;
        match elem {
            0 | 7 => prim = self.r.u8()?,
            3 => {
                let _type_name = self.r.string()?;
            }
            4 => {
                let _type_name = self.r.string()?;
                let _library = self.r.i32()?;
            }
            _ => {}
        }
        if count > 16_000_000 {
            return Err(format!("array of {count} elements is too large"));
        }
        let val = match elem {
            0 | 7 => self.prim_array(prim, count)?,
            // Object arrays, including arrays of Class/SystemClass instances.
            2 | 3 | 4 | 5 => Val::Arr(self.read_object_elements(count)?),
            6 => {
                let mut arr = Vec::with_capacity(count);
                for _ in 0..count {
                    arr.push(Val::Str(self.r.string()?));
                }
                Val::Arr(arr)
            }
            other => return Err(format!("unsupported array element type {other}")),
        };
        self.ids.insert(id, val.clone());
        Ok(val)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_garbage() {
        assert!(parse(&[0xff, 0xff, 0xff, 0xff]).is_err());
        assert!(parse(b"not a stream at all").is_err());
    }

    #[test]
    fn seven_bit_string_length() {
        let mut r = Reader::new(&[0x02, b'h', b'i']);
        assert_eq!(r.string().unwrap(), "hi");
        // 130 = 0x82, 0x01 in 7-bit form.
        let mut long = vec![0x82, 0x01];
        long.extend(std::iter::repeat(b'a').take(130));
        assert_eq!(Reader::new(&long).string().unwrap().len(), 130);
    }
}
