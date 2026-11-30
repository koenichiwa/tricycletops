#[derive(Copy, Clone, Debug, PartialEq, Eq, defmt::Format)]
pub enum IndicatorState {
    Advertising,
    Connected,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BlinkPattern {
    pub on_ms: u32,
    pub off_ms: u32,
}

impl IndicatorState {
    pub const fn pattern(&self) -> BlinkPattern {
        match self {
            Self::Advertising => BlinkPattern {
                on_ms: 500,
                off_ms: 500,
            },
            Self::Connected => BlinkPattern {
                on_ms: 1000,
                off_ms: 0,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_indicator_state_patterns() {
        assert_eq!(
            IndicatorState::Advertising.pattern(),
            BlinkPattern {
                on_ms: 500,
                off_ms: 500
            }
        );
        assert_eq!(
            IndicatorState::Connected.pattern(),
            BlinkPattern {
                on_ms: 1000,
                off_ms: 0
            }
        );
    }
}
