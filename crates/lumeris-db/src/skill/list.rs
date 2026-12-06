//! `SkillList.xml`: job → `[(skill id, job level)]`.

use std::collections::{HashMap, HashSet};

use crate::data::num::parse_int;
use crate::data::xml::{attr, elements, inner_text, name_lc, parse_document, parse_xml_bytes};
use crate::global::PcJob;

pub type SkillTree = HashMap<PcJob, Vec<(u32, u8)>>;

/// The tree plus (`<Skills>` elements seen, errors). Only an offending `<Skills>` or `<SkillID>` is skipped; the
/// rest of the file still loads.
pub fn parse_skill_list(bytes: &[u8]) -> Result<(SkillTree, u32, u32), String> {
    let text = parse_xml_bytes(bytes).map_err(|e| e.to_string())?;
    let doc = parse_document(&text).map_err(|e| e.to_string())?;
    let root = doc.root_element();
    if root.tag_name().name() != "SkillList" {
        return Err("no <SkillList> root".into());
    }
    let mut tree = SkillTree::new();
    // duplicate check beside the lists, so a large file stays linear
    let mut seen = HashSet::new();
    let (mut rows, mut errors) = (0, 0);
    for i in elements(root).filter(|i| name_lc(*i) == "skills") {
        rows += 1;
        let Some(job) = attr(i, "Job").and_then(PcJob::parse) else {
            tracing::error!("SkillList.xml: bad Job {:?}", attr(i, "Job"));
            errors += 1;
            continue;
        };
        let list = tree.entry(job).or_default();
        for k in elements(i).filter(|k| name_lc(*k) == "skillid") {
            let id = parse_int::<u32>(&inner_text(k));
            let lv = attr(k, "JobLV").and_then(parse_int::<u8>);
            match (id, lv) {
                (Some(id), Some(lv)) if seen.insert((job, id)) => list.push((id, lv)),
                _ => {
                    tracing::error!("SkillList.xml: job {}: bad or duplicate <SkillID> {:?}", job.0, inner_text(k));
                    errors += 1;
                }
            }
        }
    }
    Ok((tree, rows, errors))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_and_skip() {
        let x = "<SkillList>//x<Skills Job=\"swordman\"><SkillID JobLV=\"1\">2115</SkillID><SkillID JobLV=\"2\">2115</SkillID>\
                 <SkillID>9</SkillID><SkillID JobLV=\"3\">100</SkillID></Skills><Skills Job=\"NOPE\"/>\
                 <Skills Job=\"1\"><SkillID JobLV=\"4\">5</SkillID></Skills><skills Job=\"Gardner\"/></SkillList>";
        let (t, rows, errs) = parse_skill_list(x.as_bytes()).unwrap();
        assert_eq!((rows, errs), (4, 3));
        assert_eq!(t[&PcJob::SWORDMAN], [(2115, 1), (100, 3), (5, 4)]);
        assert_eq!(t[&PcJob::GARDNER], []);
        assert!(parse_skill_list(b"<Other/>").is_err());
    }
}
