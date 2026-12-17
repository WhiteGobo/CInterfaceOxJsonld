use std::ptr;
use std::fmt;
use std::error;
use std::ffi::{CString, CStr};
use std::os::raw::{c_char, c_void};
use oxrdf::{Quad, NamedOrBlankNode, NamedNode, Term, GraphName, TermRef, LiteralRef};
use oxrdf::vocab::xsd;


use crate::ext_cirihelper::{normalize_as_n3, free};

enum TERMTYPE {
    Uri = 0,
    BNode = 1,
    TypedLiteral = 2,
    LangLiteral = 3,
}

pub type TripleHandler = extern "C" fn(
    *const c_char, u8,
    *const c_char,
    *const c_char, *const c_char, u8,
    *const c_char, u8,
    *mut c_void
    ) -> i8;


fn create_optional_ptr(x: Option<String>)
    -> Result<(CString, *const c_char), String>
{
    // destroys memory if x_c is Option<CString>
    let (x_c, tmp) = match x.clone() {
        Some(x) => (match CString::new(x) {
            Ok(y) => y,
            _=>{return Err("".to_string());}
        }, true),
        None => (CString::new("").unwrap(), false),
    };
    let x_ptr = match tmp {
        true => x_c.as_ptr(),
        false => ptr::null(),
    };
    return Ok((x_c, x_ptr));
}

#[derive(Debug)]
pub enum CallHookError {
    DuringCall(i8),
    TransformSubjVal,
    TransformPredVal,
    TransformObjVal,
    TransformObjSuffix,
    TransformGraphId,
}
impl error::Error for CallHookError {}

impl fmt::Display for CallHookError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use CallHookError::{DuringCall, TransformSubjVal, TransformPredVal,
                TransformObjVal, TransformObjSuffix,TransformGraphId};
        match self {
            DuringCall(x) => write!(f, "call_triplehandler failed with {}", x),
            TransformSubjVal => write!(f, "failed subject"),
            TransformPredVal => write!(f, "failed predicate"),
            TransformObjVal => write!(f, "failed object value"),
            TransformObjSuffix => write!(f, "failed object suffix"),
            TransformGraphId => write!(f, "failed graph id"),
        }
    }
}


pub fn call_hook(quad: Quad, hook: TripleHandler, hook_data: *mut c_void)
    -> Result<(), CallHookError>
{
    let subj: Wrapper = quad.subject.into();
    let pred: Wrapper = quad.predicate.into();
    let obj: Wrapper = quad.object.into();
    let graph: Wrapper = quad.graph_name.into();
    let err = hook(
        subj.get_c_value(), subj.get_type(),
        pred.get_c_value(),
        obj.get_c_value(), obj.get_c_suffix(), obj.get_type(),
        graph.get_c_value(), graph.get_type(),
        hook_data);
    if err != 0 {
        return Err(CallHookError::DuringCall(err))
    }
    return Ok(());
}


enum MyClass {
    Subject(NamedOrBlankNode),
    Predicate(NamedNode),
    Object(Term),
    Graph(GraphName),
}

struct Wrapper {
    cval_container: CString,
    cval: *const c_char,
    container_csuffix: Option<CString>,
    csuffix: *const c_char,
    termtype: u8
}

impl Wrapper {
    fn get_c_value(&self) -> *const c_char {
        self.cval
    }
    fn get_c_suffix(&self) -> *const c_char {
        self.csuffix
    }
    fn get_type(&self) -> u8 {
        self.termtype
    }
}

impl Wrapper {
    fn new(base: MyClass) -> Self {
        let termtype = base.get_type();
        let (container, cval) = base.get_cval_string();
        let (container_csuffix, csuffix) = base.get_csuffix();
        unsafe{Wrapper {
            cval_container: container,
            cval: cval,
            container_csuffix: container_csuffix,
            csuffix: csuffix,
            termtype: termtype,
        }}
    }
}

impl From<NamedOrBlankNode> for Wrapper {
    fn from(value: NamedOrBlankNode) -> Self {
        let base = MyClass::Subject(value);
        Wrapper::new(base)
    }
}
impl From<NamedNode> for Wrapper {
    fn from(value: NamedNode) -> Self {
        let base = MyClass::Predicate(value);
        Wrapper::new(base)
    }
}
impl From<Term> for Wrapper {
    fn from(value: Term) -> Self {
        let base = MyClass::Object(value);
        Wrapper::new(base)
    }
}
impl From<GraphName> for Wrapper {
    fn from(value: GraphName) -> Self {
        let base = MyClass::Graph(value);
        Wrapper::new(base)
    }
}

fn replace_singular_reverse_solidus(val: &str) -> String {
    let mut ret = String::new();
    let mut iter = val.split('\\');
    match iter.next() {
        Some(x) => {
            ret.push_str(x);
        },
        None => {return val.to_owned();},
    }
    for x in iter {
        ret.push_str("\\\\");
        ret.push_str(x);
    }
    return ret;
}

fn literal_to_n3(lit: LiteralRef) -> CString {
    let x = replace_singular_reverse_solidus(lit.value());
    let as_vec: Vec<u8> = x.into(); //needed to get correct length
    unsafe {
        let n3: *mut c_char = normalize_as_n3(as_vec.as_ptr(), as_vec.len());
        let ret = if n3.is_null(){
            let q = vec![];
            CString::from_vec_unchecked(q.into())
        } else {
            let tmp = CStr::from_ptr(n3);
            tmp.to_owned()
        };
        free(n3);
        ret
    }
}

impl MyClass {
    fn _get_csuffix(&self) -> Option<CString> {
        let val_str: Option<&str> = match self {
            MyClass::Object(x) => match x {
                    Term::Literal(lit) => {
                        if let Some(y) = lit.language() {
                            Some(y)
                        } else if xsd::STRING == lit.datatype() {
                            None
                        } else {
                            Some(lit.datatype().as_str())
                        }
                    },
                    _ => None,
            },
            _ => None,
        };
        match val_str {
            None => None,
            Some(x) => unsafe{
                Some(CString::from_vec_unchecked(x.into()))
            },
        }
    }
    fn _get_cvalue(&self) -> CString {
        let val_str: &str = match self {
            MyClass::Subject(x) => match x {
                NamedOrBlankNode::NamedNode(y) => y.as_str(),
                NamedOrBlankNode::BlankNode(y) => y.as_str(),
            },
            MyClass::Predicate(y) => y.as_str(),
            MyClass::Object(x) => match x {
                    Term::NamedNode(y) => y.as_str(),
                    Term::BlankNode(y) => y.as_str(),
                    Term::Literal(lit) => {
                        return literal_to_n3(lit.as_ref());
                    },
                    //Term::Triple(_) => 1,
            },
            MyClass::Graph(x) => match x {
                GraphName::NamedNode(y) => y.as_str(),
                GraphName::BlankNode(y) => y.as_str(),
                GraphName::DefaultGraph => "",
            },
        };
        unsafe{
            CString::from_vec_unchecked(val_str.into())
        }
    }
    fn get_csuffix(&self) -> (Option<CString>, *const c_char) {
        let container = self._get_csuffix();
        match container {
            None => (None, ptr::null()),
            Some(c) => {
                let ptr = c.as_ptr();
                (Some(c), ptr)
            }
        }
    }

    fn get_cval_string(&self) -> (CString, *const c_char) {
        let ret = self._get_cvalue();
        let ret_ptr = match self {
            MyClass::Graph(GraphName::DefaultGraph) => {
                ptr::null()
            },
            _ => {
                ret.as_ptr()
            },
        };
        (ret, ret_ptr)
    }

    fn get_type(&self) -> u8 {
        match self {
            MyClass::Subject(x) => match x {
                NamedOrBlankNode::NamedNode(_) => 0,
                NamedOrBlankNode::BlankNode(_) => 1,
            },
            MyClass::Predicate(_) => 0,
            MyClass::Object(x) => match x {
                    Term::NamedNode(_) => 0,
                    Term::BlankNode(_) => 1,
                    Term::Literal(lit) => match lit.language() {
                        None => 2,
                        Some(_) => 3,
                    },
                    //Term::Triple(_) => 1,
            },
            MyClass::Graph(x) => match x {
                GraphName::NamedNode(_) => 0,
                GraphName::BlankNode(_) => 1,
                GraphName::DefaultGraph => 1,
            },
        }
    }
}
