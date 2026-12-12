//! Lightweight language, theme and per-user settings. No dependencies.
use std::{borrow::Cow, path::PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language { #[default] English, Danish }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings { pub language: Language, pub light: bool }
impl Settings {
    fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        for line in text.lines() {
            match line.trim() {
                "language=en" => settings.language = Language::English,
                "language=da" => settings.language = Language::Danish,
                "theme=light" => settings.light = true,
                "theme=dark" => settings.light = false,
                _ => {}
            }
        }
        settings
    }
    fn serialize(self) -> String {
        format!("language={}\ntheme={}\n", if self.language == Language::English {"en"} else {"da"}, if self.light {"light"} else {"dark"})
    }
    fn path() -> Option<PathBuf> {
        std::env::var_os("APPDATA").or_else(|| std::env::var_os("LOCALAPPDATA")).filter(|p| !p.is_empty()).map(|p| PathBuf::from(p).join("Calculator").join("settings.ini"))
    }
    pub fn load() -> Self {
        Self::path().and_then(|p| std::fs::read_to_string(p).ok()).map(|s|Self::parse(&s)).unwrap_or_default()
    }
    pub fn save(self) -> std::io::Result<()> {
        let path = Self::path().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound,"APPDATA unavailable"))?;
        if let Some(dir) = path.parent() { std::fs::create_dir_all(dir)?; }
        std::fs::write(path, self.serialize())
    }
}
impl Language {
    pub fn text(self, s: &str) -> &str {
        if self == Self::Danish { return s; }
        match s {
        "Lommeregner" => "Calculator",
        "Konverteringsprogram" => "Converters",
        "Videnskabelig" => "Scientific",
        "Grafisk afbildning" => "Graphing",
        "Programmør" => "Programmer",
        "Datoberegning" => "Date calculation",
        "Valuta" => "Currency",
        "Rumfang" => "Volume",
        "Længde" => "Length",
        "Vægt og masse" => "Weight and mass",
        "Temperatur" => "Temperature",
        "Energi" => "Energy",
        "Areal" => "Area",
        "Hastighed" => "Speed",
        "Tid" => "Time",
        "Strøm" => "Electric current",
        "Tryk" => "Pressure",
        "Vinkel" => "Angle",
        "Rul for flere" => "Scroll for more",
        "Funktioner" => "Functions",
        "Oversigt" => "History",
        "Hukommelse" => "Memory",
        "Ingen gemte tal" => "No stored numbers",
        "Der er ingen historik endnu." => "There is no history yet.",
        "Ryd historik" => "Clear history",
        "Bitvis / NOT" => "Bitwise / NOT",
        "Angiv et udtryk f(x)" => "Enter an expression f(x)",
        "Trigonometri / funktioner" => "Trigonometry / functions",
        "Forskel mellem datoer" => "Difference between dates",
        "Fra (ÅÅÅÅ-MM-DD)" => "From (YYYY-MM-DD)",
        "Til (ÅÅÅÅ-MM-DD)" => "To (YYYY-MM-DD)",
        "Ugyldige datoer" => "Invalid dates",
        "Byt datoer" => "Swap dates",
        "Fra: i dag" => "From: today",
        "Læg dage til (kan være negativ)" => "Add days (can be negative)",
        "Beregn" => "Calculate",
        "Byt" => "Swap",
        "Manuel kurs" => "Manual rate",
        "Manuel valutakurs – ikke live" => "Manual exchange rate – not live",
        "Omregnes automatisk · offline" => "Converts automatically · offline",
        "Indstillinger" => "Settings",
        "Sprog" => "Language",
        "Udseende" => "Appearance",
        "Mørkt" => "Dark",
        "Lyst" => "Light",
        "Tilbage" => "Back",
        "Ændringer gemmes automatisk." => "Changes are saved automatically.",
        "Indstillingerne kunne ikke gemmes." => "Could not save settings.",
        "Vælg dit foretrukne sprog." => "Choose your preferred language.",
        "Vælg programmets farvetema." => "Choose the application theme.",
        "Kunne ikke registrere vinduet." => "Could not register the window.",
        "Kunne ikke oprette vinduet." => "Could not create the window.",
        "Danmark - Krone" => "Denmark - Krone",
        "Europa - Euro" => "Europe - Euro",
        "USA - Dollar" => "United States - Dollar",
        "Sverige - Krona" => "Sweden - Krona",
        "Norge - Krone" => "Norway - Krone",
        "Milliliter" => "Millilitre",
        "Centiliter" => "Centilitre",
        "Liter" => "Litre",
        "Kubikmeter" => "Cubic metre",
        "USA - Gallon" => "US gallon",
        "Pint" => "US pint",
        "Millimeter" => "Millimetre",
        "Centimeter" => "Centimetre",
        "Meter" => "Metre",
        "Kilometer" => "Kilometre",
        "Tomme" => "Inch",
        "Fod" => "Foot",
        "Milligram" => "Milligram",
        "Gram" => "Gram",
        "Kilogram" => "Kilogram",
        "Ton" => "Metric tonne",
        "Pund" => "Pound",
        "Ounce" => "Ounce",
        "Kalorie" => "Calorie",
        "Kilokalorie" => "Kilocalorie",
        "Watt-time" => "Watt-hour",
        "Kilowatt-time" => "Kilowatt-hour",
        "Kvadratcentimeter" => "Square centimetre",
        "Kvadratmeter" => "Square metre",
        "Hektar" => "Hectare",
        "Kvadratkilometer" => "Square kilometre",
        "Kvadratfod" => "Square foot",
        "Meter pr. sekund" => "Metre per second",
        "Kilometer i timen" => "Kilometres per hour",
        "Mil i timen" => "Miles per hour",
        "Knob" => "Knot",
        "Fod pr. sekund" => "Feet per second",
        "Sekund" => "Second",
        "Minut" => "Minute",
        "Time" => "Hour",
        "Dag" => "Day",
        "Uge" => "Week",
        "År" => "Year",
        "Mikroampere" => "Microampere",
        "Atmosfære" => "Atmosphere",
        "Grad" => "Degree",
        "Gradian" => "Gradian",
        "Buesekund" => "Arcsecond",
        "Bueminut" => "Arcminute",
        "Omdrejning" => "Revolution",
        "Udtrykket er for langt" => "Expression is too long",
        "Ugyldigt udtryk" => "Invalid expression",
        "Resultatet er ikke defineret" => "Result is undefined",
        "Fakultet kræver et helt tal fra 0 til 170" => "Factorial requires an integer from 0 to 170",
        "Division med nul" => "Cannot divide by zero",
        "Mangler en slutparentes" => "Missing closing parenthesis",
        "Ugyldigt tal" => "Invalid number",
        "Mangler et tal" => "Missing number",
        "Tangens er ikke defineret" => "Tangent is undefined",
        "Tallet overstiger 64 bit" => "Number exceeds 64 bits",
            _ => s,
        }
    }
    pub fn numeric(self, s: &str) -> Cow<'_, str> {
        match self {
            Self::English if s.contains(',') => Cow::Owned(s.replace(',', ".")),
            Self::Danish if s.contains('.') => Cow::Owned(s.replace('.', ",")),
            _ => Cow::Borrowed(s),
        }
    }
    pub fn error(self, s: &str) -> Cow<'_, str> {
        if self == Self::English {
            if let Some(name) = s.strip_prefix("Mangler parentes efter ") {return Cow::Owned(format!("Missing parenthesis after {name}"));}
            if let Some(name) = s.strip_prefix("Ukendt funktion: ") {return Cow::Owned(format!("Unknown function: {name}"));}
        }
        Cow::Borrowed(self.text(s))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn default_settings() { assert_eq!(Settings::parse(""), Settings {language: Language::English, light:false}); }
    #[test] fn roundtrip() { for language in [Language::English, Language::Danish] { for light in [false,true] {let s = Settings{language,light};assert_eq!(Settings::parse(&s.serialize()),s);} } }
    #[test] fn invalid_settings() {assert_eq!(Settings::parse("language=xyz\ntheme=red"),Settings::default());}
    #[test] fn localization() {assert_eq!(Language::English.text("Indstillinger"),"Settings");assert_eq!(Language::Danish.text("Indstillinger"),"Indstillinger");assert_eq!(Language::English.numeric("1,25"),"1.25");assert_eq!(Language::Danish.numeric("1.25"),"1,25");assert_eq!(Language::English.error("Ukendt funktion: foo"),"Unknown function: foo");}
}
