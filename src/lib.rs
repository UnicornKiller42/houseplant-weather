//! Turn a houseplant name into a playful mood forecast.

use wasm_bindgen::prelude::*;

/// One day in the forecast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayOutlook {
    pub label: &'static str,
    pub mood: &'static str,
    pub line: &'static str,
}

/// What the page should show for a plant name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outlook {
    /// The name was blank.
    AskForName,
    /// A forecast for the named plant.
    Ready {
        plant: String,
        days: [DayOutlook; 4],
    },
}

const LABELS: [&str; 4] = ["Today", "Tomorrow", "In two days", "In three days"];

const MOODS: [&str; 4] = ["sunny", "cloudy", "drizzly", "stormy"];

const LINES: [[&str; 4]; 4] = [
    [
        "Bright and pleased. This plant is having a wide-open day.",
        "Clear and cheerful. Nothing but warm feelings in the pot.",
        "A clear spell. It looks proud of itself.",
        "High and bright. The mood is wide open sky.",
    ],
    [
        "A soft gray mood. Quiet and a little dreamy.",
        "Unhurried and gray. Happy to sit and watch the room.",
        "Overcast and calm. No big plans in the leaves.",
        "Gray but gentle. A slow day on the windowsill.",
    ],
    [
        "A light mist of feelings. Soft, still mostly fine.",
        "Wistful and damp. A small sigh, then it settles.",
        "Fine rain in the mood. Damp, not dramatic.",
        "A weepy little forecast. Theatrical and brief.",
    ],
    [
        "A loud temper. Thunder in the leaves, passing through.",
        "A blustery spell. The pot is putting on a show.",
        "Dark clouds and a dramatic sigh.",
        "Rough weather in its head. Lots of rumble, little rain.",
    ],
];

/// Forecast for `name`. The same name always returns the same days.
pub fn outlook(name: &str) -> Outlook {
    let plant = collapse_whitespace(name);
    if plant.is_empty() {
        return Outlook::AskForName;
    }

    let key = plant.to_lowercase();
    let days = std::array::from_fn(|day| {
        let hashed = fnv1a(format!("{key}#{day}").as_bytes());
        let mood = (hashed % 4) as usize;
        let line = ((hashed / 4) % 4) as usize;
        DayOutlook {
            label: LABELS[day],
            mood: MOODS[mood],
            line: LINES[mood][line],
        }
    });

    Outlook::Ready { plant, days }
}

/// Forecast for the page, as JSON. Same days as `outlook`.
#[wasm_bindgen]
pub fn forecast(name: &str) -> String {
    match outlook(name) {
        Outlook::AskForName => r#"{"ok":false,"message":"Type a plant name first."}"#.to_string(),
        Outlook::Ready { plant, days } => {
            let mut json = format!(
                "{{\"ok\":true,\"plant\":\"{}\",\"days\":[",
                escape_json(&plant)
            );
            for (index, day) in days.iter().enumerate() {
                if index > 0 {
                    json.push(',');
                }
                json.push_str(&format!(
                    "{{\"label\":\"{}\",\"mood\":\"{}\",\"line\":\"{}\"}}",
                    escape_json(day.label),
                    escape_json(day.mood),
                    escape_json(day.line)
                ));
            }
            json.push_str("]}");
            json
        }
    }
}

fn collapse_whitespace(name: &str) -> String {
    let mut collapsed = String::new();
    let mut pending_space = false;
    for character in name.chars() {
        if character.is_whitespace() {
            if !collapsed.is_empty() {
                pending_space = true;
            }
        } else {
            if pending_space {
                collapsed.push(' ');
                pending_space = false;
            }
            collapsed.push(character);
        }
    }
    collapsed
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

/// Today's mood after one drink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Brightened {
    pub mood: &'static str,
    pub line: &'static str,
}

const BRIGHTER_LINE: &str = "Thanks for the water. Feeling a bit brighter.";
const FULL_LINE: &str = "I'm full, thanks.";

/// Move today's mood one step brighter. Sunny stays sunny.
pub fn brighten(mood: &str) -> Brightened {
    match mood {
        "stormy" => brighter("drizzly"),
        "drizzly" => brighter("cloudy"),
        "cloudy" => brighter("sunny"),
        "sunny" => full(),
        _ => full(),
    }
}

fn brighter(mood: &'static str) -> Brightened {
    Brightened {
        mood,
        line: BRIGHTER_LINE,
    }
}

fn full() -> Brightened {
    Brightened {
        mood: "sunny",
        line: FULL_LINE,
    }
}

/// One drink, as JSON for the page. Same mood and line as `brighten`.
#[wasm_bindgen]
pub fn water(mood: &str) -> String {
    let brighter = brighten(mood);
    format!(
        "{{\"mood\":\"{}\",\"line\":\"{}\"}}",
        escape_json(brighter.mood),
        escape_json(brighter.line)
    )
}

const STORAGE_KEY: &str = "houseplant-weather-plant";

/// Remember a successful plant name. A blank name leaves `saved` unchanged.
fn stored_forecast(saved: &mut Option<String>, name: &str) -> String {
    if let Outlook::Ready { plant, .. } = outlook(name) {
        *saved = Some(plant);
    }
    forecast(name)
}

/// Forecast JSON for a remembered name. Blank or missing names restore nothing.
fn restored_forecast(saved: Option<&str>) -> String {
    match saved {
        Some(name) if matches!(outlook(name), Outlook::Ready { .. }) => forecast(name),
        _ => String::new(),
    }
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = localStorage, catch, js_name = getItem)]
    fn local_storage_get_item(key: &str) -> Result<Option<String>, JsValue>;

    #[wasm_bindgen(js_namespace = localStorage, catch, js_name = setItem)]
    fn local_storage_set_item(key: &str, value: &str) -> Result<(), JsValue>;
}

fn read_saved_name() -> Option<String> {
    local_storage_get_item(STORAGE_KEY).ok().flatten()
}

fn write_saved_name(name: &str) {
    let _ = local_storage_set_item(STORAGE_KEY, name);
}

/// Save a successful plant name in this browser and return the same JSON as `forecast`.
/// A blank name is not saved.
#[wasm_bindgen]
pub fn remember(name: &str) -> String {
    let mut saved = None;
    let json = stored_forecast(&mut saved, name);
    if let Some(plant) = saved {
        write_saved_name(&plant);
    }
    json
}

/// Forecast JSON for the plant name saved in this browser, or an empty string.
#[wasm_bindgen]
pub fn recall() -> String {
    restored_forecast(read_saved_name().as_deref())
}

fn escape_json(text: &str) -> String {
    let mut escaped = String::new();
    for character in text.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            control if (control as u32) < 0x20 => {
                escaped.push_str(&format!("\\u{:04x}", control as u32));
            }
            other => escaped.push(other),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    const FERN_JSON: &str = concat!(
        r#"{"ok":true,"plant":"fern","days":["#,
        r#"{"label":"Today","mood":"stormy","line":"Rough weather in its head. Lots of rumble, little rain."},"#,
        r#"{"label":"Tomorrow","mood":"sunny","line":"High and bright. The mood is wide open sky."},"#,
        r#"{"label":"In two days","mood":"cloudy","line":"Unhurried and gray. Happy to sit and watch the room."},"#,
        r#"{"label":"In three days","mood":"drizzly","line":"A light mist of feelings. Soft, still mostly fine."}]}"#,
    );

    fn ready(name: &str) -> (String, [DayOutlook; 4]) {
        match outlook(name) {
            Outlook::Ready { plant, days } => (plant, days),
            Outlook::AskForName => panic!("expected a forecast for {name:?}"),
        }
    }

    #[test]
    fn blank_name_asks_for_a_plant() {
        assert_eq!(outlook("   \t\n"), Outlook::AskForName);
        assert_eq!(
            forecast(" \n "),
            r#"{"ok":false,"message":"Type a plant name first."}"#
        );
    }

    #[test]
    fn fern_has_a_stable_four_day_forecast() {
        assert_eq!(forecast("fern"), FERN_JSON);
        let (plant, days) = ready("fern");
        assert_eq!(plant, "fern");
        assert_eq!(
            days.map(|day| day.label),
            ["Today", "Tomorrow", "In two days", "In three days"]
        );
    }

    #[test]
    fn the_same_plant_always_gets_the_same_weather() {
        assert_eq!(forecast("cactus"), forecast("cactus"));
        assert_eq!(forecast("snake plant"), forecast("snake plant"));
        let (_, fern) = ready("fern");
        let (_, again) = ready("fern");
        assert_eq!(fern, again);
    }

    #[test]
    fn spacing_and_capital_letters_do_not_change_the_weather() {
        let (plant, days) = ready("  Fern   ");
        let (_, canonical) = ready("fern");
        assert_eq!(plant, "Fern");
        assert_eq!(days, canonical);

        let (collapsed, collapsed_days) = ready("snake   plant");
        let (_, compact) = ready("snake plant");
        assert_eq!(collapsed, "snake plant");
        assert_eq!(collapsed_days, compact);

        assert!(forecast("  Fern ").contains(r#""plant":"Fern""#));
    }

    #[test]
    fn different_plants_can_get_different_forecasts() {
        assert_ne!(forecast("fern"), forecast("cactus"));
    }

    #[test]
    fn every_day_uses_one_of_the_four_moods() {
        let allowed = ["sunny", "cloudy", "drizzly", "stormy"];
        for name in ["fern", "cactus", "pothos", "snake plant", "zz", "cactüs"] {
            let (_, days) = ready(name);
            for day in days {
                assert!(allowed.contains(&day.mood), "{name} had mood {}", day.mood);
                assert!(!day.line.is_empty());
            }
        }
    }

    #[test]
    fn plant_names_are_escaped_in_json() {
        let json = forecast(r#"a "b" \ c"#);
        assert!(json.starts_with(r#"{"ok":true,"plant":"a \"b\" \\ c","#));
    }

    #[test]
    fn watering_turns_stormy_into_drizzly() {
        assert_eq!(
            brighten("stormy"),
            Brightened {
                mood: "drizzly",
                line: "Thanks for the water. Feeling a bit brighter.",
            }
        );
    }

    #[test]
    fn watering_turns_drizzly_into_cloudy() {
        assert_eq!(
            brighten("drizzly"),
            Brightened {
                mood: "cloudy",
                line: "Thanks for the water. Feeling a bit brighter.",
            }
        );
    }

    #[test]
    fn watering_turns_cloudy_into_sunny() {
        assert_eq!(
            brighten("cloudy"),
            Brightened {
                mood: "sunny",
                line: "Thanks for the water. Feeling a bit brighter.",
            }
        );
    }

    #[test]
    fn watering_a_sunny_plant_leaves_it_sunny() {
        assert_eq!(
            brighten("sunny"),
            Brightened {
                mood: "sunny",
                line: "I'm full, thanks.",
            }
        );
    }

    #[test]
    fn water_json_matches_the_brighter_mood() {
        for mood in ["stormy", "drizzly", "cloudy", "sunny"] {
            let brighter = brighten(mood);
            assert_eq!(
                water(mood),
                format!(
                    "{{\"mood\":\"{}\",\"line\":\"{}\"}}",
                    brighter.mood, brighter.line
                )
            );
        }
    }

    #[test]
    fn nothing_is_remembered_until_a_plant_is_named() {
        assert_eq!(restored_forecast(None), "");
    }

    #[test]
    fn a_named_plant_is_remembered_with_its_forecast() {
        let mut saved = None;
        assert_eq!(stored_forecast(&mut saved, "fern"), forecast("fern"));
        assert_eq!(saved.as_deref(), Some("fern"));
        assert_eq!(restored_forecast(saved.as_deref()), forecast("fern"));
    }

    #[test]
    fn a_later_plant_replaces_the_remembered_one() {
        let mut saved = Some("fern".to_string());
        stored_forecast(&mut saved, "cactus");
        assert_eq!(saved.as_deref(), Some("cactus"));
        assert_eq!(restored_forecast(saved.as_deref()), forecast("cactus"));
    }

    #[test]
    fn a_blank_name_leaves_the_remembered_plant_alone() {
        let mut saved = Some("fern".to_string());
        assert_eq!(
            stored_forecast(&mut saved, " \n\t "),
            r#"{"ok":false,"message":"Type a plant name first."}"#
        );
        assert_eq!(saved.as_deref(), Some("fern"));
        assert_eq!(restored_forecast(saved.as_deref()), forecast("fern"));
    }

    #[test]
    fn the_remembered_name_matches_the_forecasted_plant() {
        let mut saved = None;
        stored_forecast(&mut saved, "  Fern   ");
        assert_eq!(saved.as_deref(), Some("Fern"));
        assert_eq!(restored_forecast(saved.as_deref()), forecast("Fern"));
        let (_, fern_days) = ready("fern");
        let (_, restored_days) = ready("Fern");
        assert_eq!(restored_days, fern_days);

        stored_forecast(&mut saved, r#"a "b" \ c"#);
        assert_eq!(saved.as_deref(), Some(r#"a "b" \ c"#));
        assert_eq!(restored_forecast(saved.as_deref()), forecast(r#"a "b" \ c"#));
    }

    #[test]
    fn a_blank_saved_name_restores_nothing() {
        assert_eq!(restored_forecast(Some("   ")), "");
    }
}
