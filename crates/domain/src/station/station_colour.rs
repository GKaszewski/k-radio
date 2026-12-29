use crate::errors::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StationColour {
    Red,
    Orange,
    Yellow,
    Green,
    Teal,
    Blue,
    Purple,
    Pink,
}

const NAMES: [(StationColour, &str); 8] = [
    (StationColour::Red, "red"),
    (StationColour::Orange, "orange"),
    (StationColour::Yellow, "yellow"),
    (StationColour::Green, "green"),
    (StationColour::Teal, "teal"),
    (StationColour::Blue, "blue"),
    (StationColour::Purple, "purple"),
    (StationColour::Pink, "pink"),
];

impl StationColour {
    pub fn parse(name: &str) -> Result<Self, DomainError> {
        NAMES
            .iter()
            .find(|(_, known)| *known == name)
            .map(|(colour, _)| *colour)
            .ok_or_else(|| DomainError::InvalidInput(format!("unknown station colour: {name}")))
    }

    pub fn name(&self) -> &'static str {
        NAMES
            .iter()
            .find(|(colour, _)| colour == self)
            .map_or("blue", |(_, name)| name)
    }
}
