//! A single short cue while walking. The brief is a paged snapshot so
//! expiring messages cannot move a line while somebody is reading it.
use sim::survival::{Faction, WorldSim};
use std::collections::VecDeque;

#[derive(Default)]
pub(crate) struct Brief {
    pages: VecDeque<String>,
    pub page: usize,
}

impl Brief {
    pub fn current(&self) -> Option<&str> {
        self.pages.front().map(String::as_str)
    }

    pub fn label(&self) -> &'static str {
        match self.pages.len() {
            0 => "简报",
            1 => "收起",
            _ => "下页",
        }
    }

    pub fn close(&mut self) {
        self.pages.clear();
        self.page = 0;
    }

    pub fn advance(&mut self, s: &WorldSim) {
        if self.pages.pop_front().is_some() {
            self.page = if self.pages.is_empty() {
                0
            } else {
                self.page + 1
            };
            return;
        }
        self.page = 1;
        let mut lines = Vec::new();
        let mut add = |title: &str, value: &str| {
            if value.is_empty() {
                return;
            }
            let translated = super::phone_words(value);
            let body = translated.as_deref().unwrap_or(value);
            lines.extend(wrap(&format!("【{title}】{body}"), 20));
        };
        add("目标", &s.objective_zh);
        if let Some(msg) = &s.sms {
            add(&msg.sender, &msg.zh);
        }
        add("附近", &s.prompt);
        if s.subtitle_ttl > 0. {
            add("街头", &s.subtitle_zh);
        }
        if let Some(r) = &s.radio_feed {
            add(&r.unit, &format!("{}  {}", r.code_en, r.text_zh));
        }
        let (iron, coal) = s.selected_barricade.cost();
        let people = s.militia.iter().filter(|m| m.hp > 0.).count();
        let ours = s.tanks.iter().filter(|t| t.faction == Faction::Pla).count();
        let theirs = s
            .tanks
            .iter()
            .filter(|t| t.faction == Faction::Russia)
            .count();
        let i = &s.inv;
        add("街区", &format!("民兵 {people} 人  我方装甲 {ours}  俄军装甲 {theirs}\n废铁 {}  煤 {}  柴 {}\n{}需铁 {iron}  煤 {coal}", i.scrap, i.coal, i.wood, s.selected_barricade.label()));
        add(
            "随身",
            &format!(
                "绷带 {}  药 {}  食物 {}  水 {}  暖贴 {}\n现金 ¥{:.0}  病 {:.0}  {}",
                i.bandage,
                i.medicine,
                i.food,
                i.water,
                i.warmer,
                s.purse.cash,
                s.body.illness,
                if s.body.coat_bonus > 0. {
                    "厚棉袄"
                } else {
                    ""
                }
            ),
        );
        if i.has_rifle {
            add(
                "主武器",
                &format!("{}  弹 {}", i.active_primary.short_label(), i.ammo),
            );
        }
        if i.total_at_ammo() > 0 {
            add(
                "反坦",
                &format!(
                    "{} ×{}  共 {}",
                    i.active_at.short_label(),
                    i.at_ammo(i.active_at),
                    i.total_at_ammo()
                ),
            );
        }
        add(
            "物资",
            &format!(
                "手雷 {}  烟雾 {}  火瓶 {}  FPV {}",
                i.grenades, i.smoke_grenades, i.molotov, i.friendly_fpv
            ),
        );
        if i.has_radio {
            add(
                "电台",
                &format!("剩余 {}  冷却 {:.0}s", i.radio_strikes, s.radio_cd),
            );
        }
        let pages = lines.chunks(7);
        let total = pages.len();
        for (n, page) in pages.enumerate() {
            self.pages.push_back(format!(
                "黑河简报    {} / {total}     点卡片收起\n\n{}",
                n + 1,
                page.join("\n")
            ));
        }
    }
}

// At 860 logical pixels the space between the stick and the buttons is
// 374 px. Reserve 20 em for 16 px type and use a conservative Latin width.
fn width(c: char) -> usize {
    if c.is_ascii_digit() || c.is_ascii_lowercase() || c == ' ' {
        2
    } else {
        3
    }
}

fn wrap(value: &str, columns: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut row = String::new();
    let mut used = 0;
    for c in value.chars() {
        if c == '\n' || used + width(c) > columns * 3 {
            lines.push(std::mem::take(&mut row));
            used = 0;
        }
        if c != '\n' {
            used += width(c);
            row.push(c);
        }
    }
    if !row.is_empty() {
        lines.push(row);
    }
    lines
}

fn short(value: &str, columns: usize) -> String {
    let mut used = 0;
    let mut row = String::new();
    for c in value.chars() {
        if c == '\n' || used + width(c) > (columns - 1) * 3 {
            row.push('…');
            break;
        }
        used += width(c);
        row.push(c);
    }
    row
}

pub(crate) fn objective(value: &str) -> String {
    let goal = if value.starts_with("活到 07:00") {
        "活到 07:00  ·  更多 → H 召集"
    } else {
        value.split(['。', '\n']).next().unwrap_or(value)
    };
    format!("目标  {}", short(goal, 19))
}

pub(crate) fn cue(s: &WorldSim, paused: bool) -> String {
    let line: &str = if let Some(r) = s.radio_feed.as_ref().filter(|r| r.urgent) {
        &r.text_zh
    } else if paused {
        "已暂停  ·  点左上角继续"
    } else if !s.prompt.is_empty() {
        &s.prompt
    } else if s.subtitle_ttl > 0. && !s.subtitle_zh.is_empty() {
        &s.subtitle_zh
    } else if let Some(r) = &s.radio_feed {
        &r.text_zh
    } else if s.sms.is_some() {
        "收到短信  ·  点简报查看"
    } else {
        ""
    };
    let translated = super::phone_words(line);
    let mut rows = wrap(translated.as_deref().unwrap_or(line), 18);
    if rows.len() > 2 {
        rows.truncate(2);
        rows[1] = short(&format!("{}…", rows[1]), 18);
    }
    rows.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_messages_fit_the_smallest_landscape_without_losing_text() {
        let msg = "18:30 中央街民兵互助点激活，20:00 社区储备箱与求救居民刷新。".repeat(15);
        let lines = wrap(&msg, 20);
        assert_eq!(lines.concat(), msg);
        assert!(lines
            .iter()
            .all(|line| line.chars().map(width).sum::<usize>() <= 60));
        assert!(lines.len() > 8);
        assert_eq!(
            objective("活到 07:00，或按 H 集结市民抵抗！\n其他"),
            "目标  活到 07:00  ·  更多 → H 召集"
        );
        let mut brief = Brief {
            pages: lines.into(),
            page: 1,
        };
        assert_eq!(brief.label(), "下页");
        brief.close();
        assert_eq!(brief.label(), "简报");
    }

    #[test]
    fn first_night_cues_do_not_stack_and_the_full_brief_is_stable() {
        let (city, _) = sim::load_heihe().unwrap();
        let mut s = WorldSim::new(&city);
        s.radio_feed = None;
        s.prompt = "附近发生了新事件".into();
        s.subtitle_zh = "有人正在走来".into();
        s.subtitle_ttl = 3.;
        assert_eq!(cue(&s, false), s.prompt);
        assert!(cue(&s, true).contains("暂停"));
        let mut brief = Brief::default();
        brief.advance(&s);
        let first = brief.current().unwrap().to_owned();
        s.prompt.clear();
        assert_eq!(cue(&s, false), s.subtitle_zh);
        assert_eq!(brief.current().unwrap(), first);
        assert!(brief.pages.iter().all(|p| p.lines().count() <= 9));
        assert!(brief.pages.len() > 1);
        brief.advance(&s);
        assert_eq!(brief.page, 2);
        while brief.current().is_some() {
            brief.advance(&s);
        }
        assert_eq!(brief.page, 0);
        assert_eq!(brief.label(), "简报");
    }
}
