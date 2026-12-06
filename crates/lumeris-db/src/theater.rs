//! Theater schedule: `TheaterSchedule.xml` and the pure schedule lookups.
use roxmltree::Node;

use crate::data::num::parse_int;
use crate::data::xml::{XmlRecord, inner_text, name_lc, parse_document, parse_xml_bytes, walk_factory};
use crate::data::{LoadCx, LoadError, LoadStat, Table};

/// One scheduled movie of a theater map.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Movie {
    /// Title shown by the client.
    pub name: String,
    pub map_id: u32,
    pub ticket: u32,
    pub url: String,
    /// Start time of day, as seconds since midnight.
    pub start: u32,
    pub duration_min: i32,
}

impl XmlRecord for Movie {
    /// Reads the leaves under a parent named `movie`.
    fn visit(&mut self, parent: Node, cur: Node) -> Result<(), String> {
        if name_lc(parent) != "movie" {
            return Ok(());
        }
        let t = inner_text(cur);
        let num = |s: &str| parse_int::<i64>(s).ok_or_else(|| format!("bad number {s:?}"));
        match name_lc(cur).as_str() {
            "name" => self.name = t,
            "mapid" => self.map_id = parse_int(&t).ok_or("bad MapID")?,
            "ticket" => self.ticket = parse_int(&t).ok_or("bad Ticket")?,
            "url" => self.url = t,
            "starttime" => {
                // `h:m`, split on ':'; hours 0..24, minutes 0..60; extra parts are ignored.
                let mut p = t.split(':');
                let h = num(p.next().unwrap_or(""))?;
                let m = num(p.next().ok_or("StartTime without ':'")?)?;
                if !(0..24).contains(&h) || !(0..60).contains(&m) {
                    return Err(format!("bad StartTime {t:?}"));
                }
                self.start = (h * 3600 + m * 60) as u32;
            }
            "duration" => self.duration_min = parse_int(&t).ok_or("bad Duration")?,
            _ => {}
        }
        Ok(())
    }
}

/// The movie with the smallest start; of equal starts, the first one.
fn earliest<'a>(it: impl Iterator<Item = &'a Movie>) -> Option<&'a Movie> {
    it.reduce(|a, b| if b.start < a.start { b } else { a })
}

/// Map id → movies in file order.
#[derive(Debug, Default, Clone)]
pub struct TheaterDb(pub Table<u32, Vec<Movie>>);

impl TheaterDb {
    fn movies(&self, map: u32) -> &[Movie] {
        self.0.get(&map).map_or(&[], Vec::as_slice)
    }

    /// The earliest start strictly after `now` (local seconds since midnight), else the earliest overall
    /// (tomorrow). Ties: file order.
    pub fn next_movie(&self, map: u32, now: u32) -> Option<&Movie> {
        let m = self.movies(map);
        earliest(m.iter().filter(|x| x.start > now)).or_else(|| earliest(m.iter()))
    }

    /// The movie playing at `now`: started strictly before `now` and not yet over.
    pub fn current_movie(&self, map: u32, now: u32) -> Option<&Movie> {
        let playing =
            |x: &&Movie| x.start < now && i64::from(x.start) + i64::from(x.duration_min) * 60 > i64::from(now);
        earliest(self.movies(map).iter().filter(playing))
    }

    /// All entries: `(map id, movies in file order)` in first-seen map order.
    pub fn maps(&self) -> impl Iterator<Item = (u32, &[Movie])> {
        self.0.iter().filter_map(|v| Some((v.first()?.map_id, v.as_slice())))
    }

    /// The rows of the theater schedule packet: stable sort by start.
    pub fn schedule(&self, map: u32) -> Vec<&Movie> {
        let mut v: Vec<&Movie> = self.movies(map).iter().collect();
        v.sort_by_key(|m| m.start);
        v
    }
}

/// `TheaterSchedule.xml` text, appending to `db`.
/// A bad element skips only its movie; the rest of the file still loads.
pub fn parse_theater(text: &str, db: &mut TheaterDb, st: &mut LoadStat) -> Result<(), String> {
    let doc = parse_document(text).map_err(|e| e.to_string())?;
    for (m, errs) in walk_factory::<Movie>(doc.root_element()) {
        st.rows += 1;
        if let Some(e) = errs.first() {
            tracing::warn!("TheaterSchedule.xml: {e}; movie skipped");
            st.errors += 1;
            continue;
        }
        db.0.entry_or_default(m.map_id).push(m);
    }
    st.keys = db.0.len() as u32;
    Ok(())
}

/// Loads `TheaterSchedule.xml`. The file is optional and a failure only logs a warning.
pub fn load(cx: &mut LoadCx) -> Result<TheaterDb, LoadError> {
    const FILE: &str = "DB/TheaterSchedule.xml";
    let mut db = TheaterDb::default();
    let mut st = LoadStat { file: FILE.into(), ..LoadStat::default() };
    if let Some(b) = cx.read_bytes_opt(FILE) {
        let r = parse_xml_bytes(&b).map_err(|e| e.to_string()).and_then(|t| parse_theater(&t, &mut db, &mut st));
        if let Err(e) = r {
            tracing::warn!("{FILE}: {e}");
            st.errors += 1;
        }
    }
    cx.report.push(st);
    Ok(db)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn movie(start: &str, dur: i32) -> String {
        format!(
            "<Movie><Name>M{start}</Name><MapID>7</MapID><StartTime>{start}</StartTime><Duration>{dur}</Duration></Movie>"
        )
    }

    #[test]
    fn schedule_lookups() {
        let mut db = TheaterDb::default();
        let mut st = LoadStat::default();
        let x = ["14:00", "17:30", "17:30:9", "15:00", "24:00", "9"].map(|s| movie(s, 30)).concat();
        parse_theater(&format!("<TheaterSchedule>{x}</TheaterSchedule>"), &mut db, &mut st).unwrap();
        assert_eq!((st.rows, st.keys, st.errors), (6, 1, 2));
        let s = |h: u32, m: u32| h * 3600 + m * 60;
        assert_eq!(db.next_movie(7, s(16, 0)).unwrap().name, "M17:30");
        assert_eq!(db.next_movie(7, s(18, 0)).unwrap().start, s(14, 0));
        assert_eq!(db.current_movie(7, s(14, 2)).unwrap().start, s(14, 0));
        assert!(db.current_movie(7, s(14, 0)).is_none() && db.current_movie(7, s(14, 30)).is_none());
        assert!(db.next_movie(8, 0).is_none() && db.current_movie(8, 0).is_none() && db.schedule(8).is_empty());
        let names: Vec<_> = db.schedule(7).iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["M14:00", "M15:00", "M17:30", "M17:30:9"]);
    }

    #[test]
    fn maps_in_table_order() {
        let mut db = TheaterDb::default();
        let mut st = LoadStat::default();
        let m = |map: u32, s: &str| format!("<Movie><Name>{s}</Name><MapID>{map}</MapID><StartTime>{s}</StartTime><Duration>1</Duration></Movie>");
        let x = [m(9, "10:00"), m(3, "11:00"), m(9, "09:00")].concat();
        parse_theater(&format!("<TheaterSchedule>{x}</TheaterSchedule>"), &mut db, &mut st).unwrap();
        let got: Vec<_> = db.maps().map(|(id, ms)| (id, ms.iter().map(|m| m.name.as_str()).collect::<Vec<_>>())).collect();
        assert_eq!(got, [(9, vec!["10:00", "09:00"]), (3, vec!["11:00"])]);
    }
}
