use std::process::ExitCode;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Block(u16, u16);

fn parse_time(text: &str) -> Result<u16, String> {
    let b = text.as_bytes();
    if b.len() != 5 || b[2] != b':' || ![b[0], b[1], b[3], b[4]].iter().all(u8::is_ascii_digit) {
        return Err(format!("invalid time: {text} (use HH:MM)"));
    }
    let hours = u16::from(b[0] - b'0') * 10 + u16::from(b[1] - b'0');
    let minutes = u16::from(b[3] - b'0') * 10 + u16::from(b[4] - b'0');
    if hours > 24 || minutes >= 60 || (hours == 24 && minutes != 0) {
        return Err(format!("invalid time: {text}"));
    }
    Ok(hours * 60 + minutes)
}

fn parse_block(text: &str) -> Result<Block, String> {
    let (a, b) = text.split_once('-').ok_or_else(|| format!("invalid block: {text}"))?;
    let start = parse_time(a)?;
    let end = parse_time(b)?;
    if end <= start {
        return Err(format!("block must increase within one day: {text}"));
    }
    Ok(Block(start, end))
}

fn free_blocks(window: Block, busy: &[Block]) -> Vec<Block> {
    let mut clipped: Vec<Block> = busy.iter().filter_map(|&Block(a, b)| {
        let start = a.max(window.0);
        let end = b.min(window.1);
        (start < end).then_some(Block(start, end))
    }).collect();
    clipped.sort_unstable();
    let mut free = Vec::new();
    let mut end = window.0;
    for Block(a, b) in clipped {
        if a > end {
            free.push(Block(end, a));
        }
        end = end.max(b);
    }
    if end < window.1 {
        free.push(Block(end, window.1));
    }
    free
}

fn format_time(minutes: u16) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

fn run(args: &[String]) -> Result<String, String> {
    if args.is_empty() || (args.len() == 1 && args[0] == "--help") {
        return Ok("Usage: day-quilt WINDOW [BUSY_BLOCK ...]\nExample: day-quilt 09:00-17:00 09:30-10:45 12:00-13:00\nAll times are same-day HH:MM; 24:00 is allowed as an end.\n".into());
    }
    let window = parse_block(&args[0])?;
    let busy: Vec<Block> = args[1..].iter().map(|s| parse_block(s)).collect::<Result<_, _>>()?;
    let blocks = free_blocks(window, &busy);
    let total: u16 = blocks.iter().map(|Block(a,b)| b-a).sum();
    let longest = blocks.iter().map(|Block(a,b)| b-a).max().unwrap_or(0);
    let mut report = String::from("FREE BLOCKS\n");
    for Block(a,b) in blocks {
        report.push_str(&format!("{}-{}  {} min\n", format_time(a), format_time(b), b-a));
    }
    report.push_str(&format!("Free: {total} min | Busy: {} min | Longest free: {longest} min\n", window.1-window.0-total));
    Ok(report)
}

fn main() -> ExitCode {
    match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(report) => { print!("{report}"); ExitCode::SUCCESS }
        Err(error) => { eprintln!("day-quilt: {error}"); ExitCode::from(2) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_overlaps_and_touching() {
        let blocks = [Block(120, 180), Block(90, 150), Block(180, 210)];
        assert_eq!(free_blocks(Block(0, 300), &blocks), vec![Block(0, 90), Block(210, 300)]);
    }

    #[test]
    fn clips_and_ignores_disjoint() {
        assert_eq!(free_blocks(Block(60, 180), &[Block(0, 80), Block(200, 300), Block(150, 220)]), vec![Block(80, 150)]);
    }

    #[test]
    fn empty_and_fully_busy() {
        let window = Block(60, 180);
        assert_eq!(free_blocks(window, &[]), vec![window]);
        assert!(free_blocks(window, &[Block(0, 1440)]).is_empty());
    }

    #[test]
    fn accepts_midnight_endpoint() {
        assert_eq!(parse_block("23:45-24:00"), Ok(Block(1425, 1440)));
        assert_eq!(parse_block("00:00-24:00"), Ok(Block(0, 1440)));
    }

    #[test]
    fn rejects_invalid_and_overnight() {
        for input in ["9:00-10:00", "23:00-01:00", "08:00-08:00", "24:01-24:02", "00:60-01:00", "é:0-10:00"] {
            assert!(parse_block(input).is_err(), "{input}");
        }
    }

    #[test]
    fn exhaustive_small_interval_pairs_match_minute_model() {
        let window = Block(2, 7);
        let candidates: Vec<Block> = (0..10)
            .flat_map(|a| (a + 1..=10).map(move |b| Block(a, b)))
            .collect();
        for &a in &candidates {
            for &b in &candidates {
                let free = free_blocks(window, &[a, b]);
                for minute in window.0..window.1 {
                    let expected = ![a, b].iter().any(|x| x.0 <= minute && minute < x.1);
                    let actual = free.iter().any(|x| x.0 <= minute && minute < x.1);
                    assert_eq!(actual, expected);
                }
                assert!(free.windows(2).all(|w| w[0].1 < w[1].0));
            }
        }
    }

    #[test]
    fn demo_totals_and_sorted_gaps() {
        let args = ["09:00-17:00", "12:00-13:00", "09:30-10:45", "10:00-11:00", "16:30-18:00"].map(String::from);
        let report = run(&args).unwrap();
        assert_eq!(report, "FREE BLOCKS\n09:00-09:30  30 min\n11:00-12:00  60 min\n13:00-16:30  210 min\nFree: 300 min | Busy: 180 min | Longest free: 210 min\n");
    }
}
