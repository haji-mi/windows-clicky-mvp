use regex::Regex;

use crate::models::CursorPoint;

#[derive(Debug, Clone)]
pub struct ParsedPointTags {
    pub cleaned_text: String,
    pub points: Vec<CursorPoint>,
}

pub fn parse_point_tags(text: &str) -> ParsedPointTags {
    let tag_regex = Regex::new(r"\[POINT:(\d+),(\d+):([^:\]]+):screen(\d+)\]")
        .expect("point tag regex must be valid");
    let mut points = Vec::new();

    for captures in tag_regex.captures_iter(text) {
        let x = captures
            .get(1)
            .and_then(|m| m.as_str().parse::<i32>().ok())
            .unwrap_or_default();
        let y = captures
            .get(2)
            .and_then(|m| m.as_str().parse::<i32>().ok())
            .unwrap_or_default();
        let label = captures
            .get(3)
            .map(|m| m.as_str().trim().to_string())
            .unwrap_or_default();
        let screen_index = captures
            .get(4)
            .and_then(|m| m.as_str().parse::<i32>().ok())
            .unwrap_or_default();

        points.push(CursorPoint {
            x,
            y,
            label,
            screen_index,
        });
    }

    let removed_tags = tag_regex.replace_all(text, " ");
    let cleaned_text = removed_tags
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");

    ParsedPointTags {
        cleaned_text,
        points,
    }
}

#[cfg(test)]
mod tests {
    use super::parse_point_tags;

    #[test]
    fn parses_point_tags_and_strips_from_text() {
        let input = "Click [POINT:100,200:Save:screen1] now";
        let parsed = parse_point_tags(input);

        assert_eq!(parsed.points.len(), 1);
        assert_eq!(parsed.points[0].x, 100);
        assert_eq!(parsed.points[0].y, 200);
        assert_eq!(parsed.points[0].label, "Save");
        assert_eq!(parsed.points[0].screen_index, 1);
        assert_eq!(parsed.cleaned_text, "Click now");
    }

    #[test]
    fn keeps_text_when_no_point_tags_present() {
        let parsed = parse_point_tags("No tags here");
        assert_eq!(parsed.points.len(), 0);
        assert_eq!(parsed.cleaned_text, "No tags here");
    }
}
