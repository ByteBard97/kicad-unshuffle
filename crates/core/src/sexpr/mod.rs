pub mod parser;
pub mod writer;

#[derive(Debug, Clone, PartialEq)]
pub enum SExpr {
    Atom { value: String, quoted: bool },
    List(Vec<SExpr>),
}

impl SExpr {
    pub fn tag(&self) -> Option<&str> {
        match self {
            SExpr::List(children) if !children.is_empty() => {
                match &children[0] {
                    SExpr::Atom { value, .. } => Some(value.as_str()),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    pub fn is_atom(&self) -> bool {
        matches!(self, SExpr::Atom { .. })
    }

    pub fn atom_value(&self) -> Option<&str> {
        match self {
            SExpr::Atom { value, .. } => Some(value.as_str()),
            _ => None,
        }
    }

    pub fn children(&self) -> &[SExpr] {
        match self {
            SExpr::List(children) => children,
            _ => &[],
        }
    }

    pub fn children_mut(&mut self) -> Option<&mut Vec<SExpr>> {
        match self {
            SExpr::List(children) => Some(children),
            _ => None,
        }
    }

    pub fn find_child(&self, tag: &str) -> Option<&SExpr> {
        self.children().iter().find(|c| c.tag() == Some(tag))
    }
}
