use super::SExpr;
use std::io::Write;

/// Write an S-expression tree to a writer in KiCad format.
/// Handles the synthetic `__kicad_dru_root` wrapper by writing each
/// child as a separate top-level expression.
pub fn write(expr: &SExpr, out: &mut dyn Write) -> std::io::Result<()> {
    if expr.tag() == Some("__kicad_dru_root") {
        // Multi-expression file (.kicad_dru): write each child as its own top-level expr
        for (i, child) in expr.children().iter().skip(1).enumerate() {
            if i > 0 {
                out.write_all(b"\n")?;
            }
            write_node(child, out, 0)?;
            out.write_all(b"\n")?;
        }
        return Ok(());
    }
    write_node(expr, out, 0)?;
    out.write_all(b"\n")?;
    Ok(())
}

pub fn write_to_string(expr: &SExpr) -> String {
    let mut buf = Vec::new();
    write(expr, &mut buf).unwrap();
    String::from_utf8(buf).unwrap()
}

fn write_node(expr: &SExpr, out: &mut dyn Write, indent: usize) -> std::io::Result<()> {
    match expr {
        SExpr::Atom { value, quoted } => {
            if *quoted || needs_quoting(value) {
                std::write!(out, "\"{}\"", escape_string(value))?;
            } else {
                std::write!(out, "{}", value)?;
            }
        }
        SExpr::List(children) => {
            if children.is_empty() {
                std::write!(out, "()")?;
            } else if is_inline_list(children) {
                // All-atom children: single line like (at 10 20 90)
                std::write!(out, "(")?;
                for (i, child) in children.iter().enumerate() {
                    if i > 0 {
                        std::write!(out, " ")?;
                    }
                    write_node(child, out, indent + 1)?;
                }
                std::write!(out, ")")?;
            } else if is_packed_list(children) {
                // Packed lists like (pts (xy ...) (xy ...) ...) — KiCad writes
                // multiple small sublists per line, indented.
                write_packed(children, out, indent)?;
            } else {
                std::write!(out, "(")?;
                // Write leading atoms on the same line as the opening paren.
                // This matches KiCad style: (footprint "name" ...\n\t(...)\n)
                let mut rest_start = 0;
                for (i, child) in children.iter().enumerate() {
                    if child.is_atom() {
                        if i > 0 {
                            std::write!(out, " ")?;
                        }
                        write_node(child, out, indent + 1)?;
                        rest_start = i + 1;
                    } else {
                        break;
                    }
                }
                for child in children.iter().skip(rest_start) {
                    writeln!(out)?;
                    write_indent(out, indent + 1)?;
                    write_node(child, out, indent + 1)?;
                }
                writeln!(out)?;
                write_indent(out, indent)?;
                std::write!(out, ")")?;
            }
        }
    }
    Ok(())
}

/// Check if this is a "packed" list — a list whose tag indicates its children
/// should be written densely, multiple per line (like `pts`, `polygon`, `polyline`).
fn is_packed_list(children: &[SExpr]) -> bool {
    if let Some(SExpr::Atom { value, .. }) = children.first() {
        matches!(
            value.as_str(),
            "pts" | "polygon" | "polyline" | "filled_polygon"
        )
    } else {
        false
    }
}

/// Write a packed list: tag on its own line, then children packed densely
/// with multiple small sublists per line (matching KiCad's format for pts blocks).
fn write_packed(children: &[SExpr], out: &mut dyn Write, indent: usize) -> std::io::Result<()> {
    std::write!(out, "(")?;

    // Write tag and any leading atoms
    let mut rest_start = 0;
    for (i, child) in children.iter().enumerate() {
        if child.is_atom() {
            if i > 0 {
                std::write!(out, " ")?;
            }
            write_node(child, out, indent + 1)?;
            rest_start = i + 1;
        } else {
            break;
        }
    }

    // Pack remaining children: for simple sublists (like (xy X Y)), write
    // multiple per line. For complex sublists, one per line.
    let remaining = &children[rest_start..];
    if remaining.is_empty() {
        std::write!(out, ")")?;
        return Ok(());
    }

    // Check if remaining children are all simple (inline-able) sublists
    let all_simple = remaining.iter().all(|c| match c {
        SExpr::List(inner) => is_inline_list(inner),
        _ => true,
    });

    if all_simple {
        // Pack multiple per line, ~80 chars wide
        let mut line_len: usize = 0;
        let indent_str_len = indent + 2; // indentation width in tabs
        for child in remaining {
            let mut buf = Vec::new();
            write_node(child, &mut buf, indent + 2)?;
            let child_str = String::from_utf8(buf).unwrap();
            let child_len = child_str.len();

            if line_len == 0 {
                // Start new line
                writeln!(out)?;
                write_indent(out, indent + 2)?;
                std::write!(out, "{}", child_str)?;
                line_len = indent_str_len * 4 + child_len; // rough estimate
            } else if line_len + 1 + child_len > 120 {
                // Line too long, start new line
                writeln!(out)?;
                write_indent(out, indent + 2)?;
                std::write!(out, "{}", child_str)?;
                line_len = indent_str_len * 4 + child_len;
            } else {
                std::write!(out, " {}", child_str)?;
                line_len += 1 + child_len;
            }
        }
    } else {
        // Complex children: one per line
        for child in remaining {
            writeln!(out)?;
            write_indent(out, indent + 1)?;
            write_node(child, out, indent + 1)?;
        }
    }

    writeln!(out)?;
    write_indent(out, indent)?;
    std::write!(out, ")")?;
    Ok(())
}

fn is_inline_list(children: &[SExpr]) -> bool {
    children.iter().all(|c| c.is_atom())
}

fn write_indent(out: &mut dyn Write, level: usize) -> std::io::Result<()> {
    for _ in 0..level {
        out.write_all(b"\t")?;
    }
    Ok(())
}

fn needs_quoting(s: &str) -> bool {
    s.is_empty() || s.contains(|c: char| c.is_whitespace() || c == '(' || c == ')' || c == '"')
}

fn escape_string(s: &str) -> String {
    // The parser preserves escape sequences as-is (e.g., \" is stored as the
    // two-character sequence backslash + quote), so we pass the value through
    // unchanged.
    s.to_string()
}
