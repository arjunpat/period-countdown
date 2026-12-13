//! Color themes users can choose in settings.
//!
//! Users store a theme as its index in [`THEMES`], so existing entries must
//! never be reordered or removed; add new themes at the end.

use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Theme {
    /// Name shown in settings.
    #[serde(rename = "n")]
    pub name: &'static str,
    /// CSS background of the countdown page.
    #[serde(rename = "b")]
    pub background: &'static str,
    /// CSS color of the completed part of the progress bar.
    #[serde(rename = "c")]
    pub completed: &'static str,
    /// CSS text color.
    #[serde(rename = "t")]
    pub text: &'static str,
}

pub const THEMES: [Theme; 10] = [
    Theme {
        name: "Yellow gradient",
        background: "linear-gradient(90deg, #fccb0b, #fc590b)",
        completed: "rgba(70, 0, 70, 0.18)",
        text: "#000",
    },
    Theme {
        name: "Beach sunset",
        background: "linear-gradient(45deg, #d53369, #cbad6d)",
        completed: "rgba(0, 0, 0, 0.16)",
        text: "#fff",
    },
    Theme {
        name: "Light blue gradient",
        background: "linear-gradient(45deg, #2980b9, #2c3e50)",
        completed: "rgba(0, 0, 0, 0.24)",
        text: "#fff",
    },
    Theme {
        name: "Cotton candy gradient",
        background: "linear-gradient(45deg, #ACB6E5, #74ebd5)",
        completed: "rgba(0, 0, 0, 0.1)",
        text: "#000",
    },
    Theme {
        name: "Pink-blue gradient",
        background: "linear-gradient(45deg, #FC5C7D, #6A82FB)",
        completed: "rgba(0, 0, 0, 0.18)",
        text: "#000",
    },
    Theme {
        name: "Instagram gradient",
        background: "linear-gradient(45deg, #fcb045, #fd1d1d, #833ab4)",
        completed: "rgba(0, 0, 0, 0.18)",
        text: "#ffffff",
    },
    Theme {
        name: "Twitch purple gradient",
        background: "linear-gradient(45deg, #6441A5, #2a0845)",
        completed: "rgba(0, 0, 0, 0.18)",
        text: "#cfcfcf",
    },
    Theme {
        name: "Purple hint gradient",
        background: "linear-gradient(45deg, #fffcdc, #d9a7c7)",
        completed: "rgba(0, 0, 0, 0.1)",
        text: "#000",
    },
    Theme {
        name: "Peach gradient",
        background: "linear-gradient(45deg, #fffbd5, #b20a2c)",
        completed: "rgba(0, 0, 0, 0.18)",
        text: "#000",
    },
    Theme {
        name: "Netflix red gradient",
        background: "linear-gradient(45deg, #8e0e00, #1f1c18)",
        completed: "rgba(0, 0, 0, 0.18)",
        text: "#cfcfcf",
    },
];
