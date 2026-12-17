pub mod config {
    use oxjsonld::{JsonLdSerializer, WriterJsonLdSerializer};
    use oxrdf::{GraphNameRef, NamedNodeRef, TermRef, NamedOrBlankNodeRef,
        BlankNodeRef,
        BlankNode,
    };
    use std::collections::HashMap;

    pub struct JSONLDSerializer {
        pub config: Option<JsonLdSerializer>,
        writer: Option<WriterJsonLdSerializer<Vec<u8>>>,
        bnodemap: HashMap<String, BlankNode>,
    }

    impl JSONLDSerializer {
        pub fn new() -> Self {
            JSONLDSerializer{
                config: Some(JsonLdSerializer::new()),
                writer: None,
                bnodemap: HashMap::new(),
            }
        }

        pub fn get_bnode(&mut self, key: &str) -> Option<BlankNodeRef> {
            let m = &mut self.bnodemap;
            if m.contains_key(key){
                match m.get(key){
                    Some(bnode) => Some(bnode.as_ref()),
                    None => None,
                }
            } else {
                let bnode = BlankNode::default();
                m.insert(key.to_owned(), bnode);
                match m.get(key){
                    Some(bnode) => Some(bnode.as_ref()),
                    None => None
                }
            }
        }

        fn in_write_state(&mut self) {
            use std::mem::replace;
            match replace(&mut self.config, None) {
                None => {},
                Some(cfg) => {
                    self.writer = Some(cfg.for_writer(Vec::new()))
                },
            }
        }

        pub fn serialize_quad(&mut self, subj: NamedOrBlankNodeRef, pred: NamedNodeRef, obj: TermRef, graph: GraphNameRef) {
            use oxrdf::QuadRef;
            self.in_write_state();
            match &mut self.writer {
                Some(w) => {
                    w.serialize_quad(QuadRef::new(subj, pred, obj, graph));
                },
                None => {},
            };
        }
        

        pub fn finish(&mut self) -> Result<Vec<u8>, ()> {
            use std::mem::replace;
            self.in_write_state();
            let writer = match replace(&mut self.writer, None) {
                None => {return Err(());},
                Some(w) => w,
            };
            let mut ret = match writer.finish() {
                Ok(x) => x,
                Err(_) => {return Err(());},
            };
            ret.push(0); //ensure trailing '\0'
            Ok(ret)
        }
    }
}

pub mod genterms {
    use crate::serializer::config::{
        JSONLDSerializer,
    };
    use oxrdf::{GraphNameRef, LiteralRef, NamedNodeRef, TermRef, NamedOrBlankNodeRef,
        Term, Literal,
    };
    use std::ffi::{c_char, CStr};

    pub fn generate_IdentifiedNode<'a>(
        value: *const c_char, value_type: u8,
        serializer: &'a mut JSONLDSerializer,
        ) -> Result<NamedOrBlankNodeRef<'a>, ()>
    {
        if value.is_null(){
            return Err(());
        }
        let obj = match unsafe{ CStr::from_ptr(value) }.to_str() {
            Ok(x) => x,
            Err(_) => {return Err(());},
        };
        match value_type {
            0 => {
                match NamedNodeRef::new(obj){
                    Ok(x) => Ok(x.into()),
                    Err(_) => Err(()),
                }
            },
            1 => match serializer.get_bnode(obj) {
                Some(x) => Ok(x.into()),
                None => Err(()),
            },
            _ => Err(())
        }
    }

    fn generate_lang_literal(
        value: *const c_char, value_suffix: *const c_char,
        serializer: &mut JSONLDSerializer,
        ) -> Result<Term, ()> 
    {
        let qq = match transform_n3_to_ox(value){
            Ok(x) => x,
            Err(_) => {return Err(());},
        };
        let value_ox = match str::from_utf8(qq.as_slice()){
            Ok(x) => x,
            Err(_) => {return Err(());},
        };

        let ret: Term = if value_suffix.is_null(){
            Literal::new_language_tagged_literal_unchecked(value_ox, "").into()
        } else {
            let suf_c = unsafe{ CStr::from_ptr(value_suffix) };
            let suf = match suf_c.to_str() {
                Ok(x) => x,
                Err(_) => {return Err(());},
            };
            Literal::new_language_tagged_literal_unchecked(value_ox, suf).into()
        };
        Ok(ret)
    }

    fn transform_unicode_to_utf8(value: [u8; 4]) -> Option<String> {
        let value_str = match str::from_utf8(&value){
            Ok(x) => x,
            Err(_) => {return None;},
        };
        let value_int = match u16::from_str_radix(value_str, 16){
            Ok(x) => x,
            Err(_) => {return None;},
        };
        Some(String::from_utf16_lossy(&[value_int]))
    }

    fn transform_n3_to_ox(value: *const c_char) -> Result<Vec<u8>, ()> {
        use std::cmp::min;
        let mut qq: Vec<u8> = Vec::new();
        let val_bytes: &[u8] = match unsafe{ CStr::from_ptr(value) }.to_str() {
            Ok(x) => x.as_bytes(),
            Err(_) => {return Err(());},
        };
        let mut i: usize = 0;
        while let Some(x) = val_bytes.get(i..min(i+2, val_bytes.len())) {
            match x {
                //TODO missing \UXXXXXXXX
                [b'\\', b'u'] => {
                    let symbol = match val_bytes.get(i+2..i+6) {
                        Some([a, b, c, d]) => {
                            transform_unicode_to_utf8([*a, *b, *c, *d])
                        },
                        Some(_) | None => {return Err(());},
                    };
                    match symbol {
                        Some(sym) => {qq.extend(sym.as_bytes());},
                        None => {return Err(());},
                    }
                    i+=5;
                },
                [b'\\', b'\\'] => {
                    i+=1; qq.push(b'\\');
                },
                [b'\\', b'n'] => {
                    i+=1; qq.push(b'\n');
                },
                [b'\\', b't'] => {
                    i+=1; qq.push(b'\t');
                },
                [b'\\', b'\''] => {
                    i+=1; qq.push(b'\'');
                },
                [b'\\', b'\"'] => {
                    i+=1; qq.push(b'\"');
                },
                [a, _] | [a] => {
                    qq.push(*a);
                },
                _ => {break;},
            }
            i += 1;
        }
        Ok(qq)
    }

    fn generate_typed_literal(
        value: *const c_char, value_suffix: *const c_char,
        serializer: &mut JSONLDSerializer,
        ) -> Result<Term, ()> 
    {
        let qq = match transform_n3_to_ox(value){
            Ok(x) => x,
            Err(_) => {return Err(());},
        };
        let qq2 = match str::from_utf8(qq.as_slice()){
            Ok(x) => x,
            Err(_) => {return Err(());},
        };

        let ret: Term = if value_suffix.is_null(){
            Literal::new_simple_literal(qq2).into()
        } else {
            let suf_c = unsafe{ CStr::from_ptr(value_suffix) };
            let suf_iri = match suf_c.to_str() {
                Ok(suf) => match NamedNodeRef::new(suf) {
                    Ok(x) => x,
                    Err(_) => {return Err(());},
                },
                Err(_) => {return Err(());},
            };
            Literal::new_typed_literal(qq2, suf_iri).into()
        };
        Ok(ret.into())
    }

   
    pub fn generate_Term<'a>(
        value: *const c_char, value_suffix: *const c_char,
        value_type: u8,
        serializer: &'a mut JSONLDSerializer,
        ) -> Result<Term, ()>
    {
        if value.is_null(){
            return Err(());
        }
        let obj = match unsafe{ CStr::from_ptr(value) }.to_str() {
            Ok(x) => x,
            Err(_) => {return Err(());},
        };
        match value_type {
            0 => {
                match NamedNodeRef::new(obj){
                    Ok(x) => Ok(x.into()),
                    Err(_) => Err(()),
                }
            },
            1 => match serializer.get_bnode(obj) {
                Some(x) => Ok(x.into()),
                None => Err(()),
            },
            2 => generate_typed_literal(value, value_suffix, serializer),
            3 => generate_lang_literal(value, value_suffix, serializer),
            _ => Err(())
        }
    }

    pub fn generate_IRI<'a>(value: *const c_char) -> Result<NamedNodeRef<'a>, ()>
    {
        if value.is_null() {
            return Err(());
        }
        let x: &str = match unsafe {CStr::from_ptr(value)}.to_str(){
            Ok(x) => x,
            Err(_) => {return Err(());},
        };
        match NamedNodeRef::new(x) {
            Ok(x) => Ok(x),
            Err(_) => Err(()),
        }
    }

    pub fn generate_Graph<'a>(
        graph_id: *const c_char, graph_type: u8,
        serializer: &'a mut JSONLDSerializer,
        ) -> Result<GraphNameRef<'a>, ()>
    {
        if graph_id.is_null(){
            return Ok(GraphNameRef::DefaultGraph);
        }
        let obj = match unsafe{ CStr::from_ptr(graph_id) }.to_str() {
            Ok(x) => x,
            Err(_) => {return Err(());},
        };
        match graph_type {
            0 => {
                match NamedNodeRef::new(obj){
                    Ok(x) => Ok(x.into()),
                    Err(_) => Err(()),
                }
            },
            1 => match serializer.get_bnode(obj) {
                Some(x) => Ok(x.into()),
                None => Err(()),
            },
            _ => Err(())
        }
    }
}
