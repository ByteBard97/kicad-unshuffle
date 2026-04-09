use crate::sort::engine::{KeyType, SortRule};
use anyhow::Result;
use std::collections::HashMap;
use std::path::Path;

pub struct SortConfig {
    pub rules: HashMap<String, SortRule>,
    pub grid_nm: i64,
}

impl SortConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let table: toml::Value = content.parse()?;
        let mut config = Self::default_all();

        if let Some(grid) = table.get("grid_mm").and_then(|v| v.as_float()) {
            config.grid_nm = (grid * 1_000_000.0).round() as i64;
        }

        if let Some(rules_table) = table.get("sort_rules").and_then(|v| v.as_table()) {
            for (tag, rule_val) in rules_table {
                if let Some(rule) = parse_rule(rule_val) {
                    config.rules.insert(tag.clone(), rule);
                }
            }
        }
        Ok(config)
    }

    pub fn default_all() -> Self {
        let mut rules = HashMap::new();

        // PCB top-level: section order, within sections sort by coordinate
        let pcb_sections: Vec<String> = [
            "version", "generator", "generator_version", "general", "paper",
            "title_block", "layers", "setup", "property", "net",
            "footprint", "gr_line", "gr_arc", "gr_circle", "gr_rect",
            "gr_poly", "gr_text", "gr_text_box", "dimension",
            "segment", "arc", "via", "zone", "group", "generated",
            "embedded_fonts", "embedded_files",
        ].iter().map(|s| s.to_string()).collect();
        rules.insert("kicad_pcb".to_string(),
            SortRule::SectionThenKey(pcb_sections, KeyType::Coordinate));

        // Schematic top-level: section order, within sections sort by raw
        let sch_sections: Vec<String> = [
            "version", "generator", "generator_version", "uuid", "paper",
            "title_block", "lib_symbols", "symbol", "wire", "bus",
            "bus_entry", "label", "global_label", "hierarchical_label",
            "netclass_flag", "no_connect", "junction", "text", "text_box",
            "table", "sheet", "sheet_instances", "group",
            "embedded_fonts", "embedded_files",
        ].iter().map(|s| s.to_string()).collect();
        rules.insert("kicad_sch".to_string(),
            SortRule::SectionThenKey(sch_sections, KeyType::Raw));

        // Symbol library: sort symbols by name
        let sym_lib_sections: Vec<String> = [
            "version", "generator", "generator_version", "symbol",
        ].iter().map(|s| s.to_string()).collect();
        rules.insert("kicad_symbol_lib".to_string(),
            SortRule::SectionThenKey(sym_lib_sections, KeyType::Name));

        // DO NOT sort within footprint or symbol blocks — KiCad is sensitive to
        // internal ordering of pads, properties, and graphics within these blocks.
        // Only sort these elements relative to each other at the top level.

        SortConfig {
            rules,
            grid_nm: 10_000, // 0.01mm
        }
    }

    pub fn default_pcb() -> Self {
        Self::default_all()
    }
}

fn parse_rule(val: &toml::Value) -> Option<SortRule> {
    let table = val.as_table()?;
    if let Some(key_str) = table.get("key").and_then(|v| v.as_str()) {
        let key_type = parse_key_type(key_str)?;
        if let Some(order_arr) = table.get("section_order").and_then(|v| v.as_array()) {
            let order: Vec<String> = order_arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string())).collect();
            Some(SortRule::SectionThenKey(order, key_type))
        } else {
            Some(SortRule::ByKey(key_type))
        }
    } else if let Some(order_arr) = table.get("section_order").and_then(|v| v.as_array()) {
        let order: Vec<String> = order_arr.iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string())).collect();
        Some(SortRule::SectionOrder(order))
    } else {
        None
    }
}

fn parse_key_type(s: &str) -> Option<KeyType> {
    match s {
        "coordinate" => Some(KeyType::Coordinate),
        "reference" => Some(KeyType::Reference),
        "name" => Some(KeyType::Name),
        "numeric" => Some(KeyType::Numeric),
        "layer_then_coordinate" => Some(KeyType::LayerThenCoordinate),
        "raw" => Some(KeyType::Raw),
        _ => None,
    }
}
