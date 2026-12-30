//! Someone at the grown-up check (`../grown_up_check.rs`) in the real
//! window, for the tests that open what waits for it.

use super::*;

const DIALOG: &str = ".grown-up-check";

impl Page {
    /// Waits for the check, with the page behind it closed and the keyboard
    /// in its field, and reads the two numbers.
    async fn asked(&self) -> Result<(u32, u32), String> {
        self.until("return document.activeElement?.name === 'grown-up-check';")
            .await?;
        let question: String = self
            .run(&format!(
                "return document.querySelector('{DIALOG} [role=status]').innerText;"
            ))
            .await?;
        let mut numbers = question
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|number| number.parse().ok());
        match (numbers.next(), numbers.next()) {
            (Some(a), Some(b)) => Ok((a, b)),
            _ => Err(format!("the check asked {question:?}")),
        }
    }

    async fn types(&self, answer: u32) -> Result<(), String> {
        self.write("[name=grown-up-check]", &answer.to_string())
            .await?;
        self.follow(&format!("{DIALOG} [type=submit]")).await
    }

    async fn closed(&self) -> Result<(), String> {
        self.until(&format!("return !document.querySelector('{DIALOG}');"))
            .await
    }

    /// A grown-up answers.
    pub async fn answers(&self) -> Result<(), String> {
        let (a, b) = self.asked().await?;
        self.types(a * b).await?;
        self.closed().await
    }

    /// A child guesses, and is asked something else.
    pub async fn misses(&self) -> Result<(), String> {
        let (a, b) = self.asked().await?;
        self.types(a + b).await?;
        self.wait_for("That isn't it. Try this one.").await?;
        if self.asked().await? == (a, b) {
            return Err("a miss asked the same question again".to_owned());
        }
        Ok(())
    }

    /// Nobody answers: Escape, on a real keyboard, closes it.
    pub async fn says_no(&self) -> Result<(), String> {
        self.asked().await?;
        let pressed = Command::new("xdotool").args(["key", "Escape"]).status();
        if !pressed.is_ok_and(|done| done.success()) {
            return Err("xdotool could not press Escape".to_owned());
        }
        self.closed().await
    }
}
