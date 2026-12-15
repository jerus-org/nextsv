use std::fmt;

use super::super::version::Semantic;
use crate::version::PreReleaseType;

/// The version digit a breaking change increments: the first non-zero one.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Default)]
pub(crate) enum Digit {
    #[default]
    Major,
    Minor,
    Patch,
}

impl Digit {
    /// The digit a new feature increments: the next one down, never below patch.
    pub(crate) fn feature(self) -> Digit {
        match self {
            Digit::Major => Digit::Minor,
            Digit::Minor | Digit::Patch => Digit::Patch,
        }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub(crate) enum Route {
    PreRelease(PreReleaseType),
    /// A release version, with the digit that a breaking change increments.
    Release(Digit),
}

impl Default for Route {
    fn default() -> Self {
        Route::Release(Digit::default())
    }
}

impl Route {
    pub(crate) fn calculate(version: &Semantic) -> Route {
        if let Some(pre_release) = &version.pre_release {
            return Route::PreRelease(pre_release.pre_type.clone());
        };
        let digit = if 0 != version.major {
            Digit::Major
        } else if 0 != version.minor {
            Digit::Minor
        } else {
            Digit::Patch
        };
        Route::Release(digit)
    }
}

impl fmt::Display for Route {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Route::PreRelease(pre_type) => write!(f, "{pre_type} pre release"),
            Route::Release(Digit::Major) => write!(f, "production"),
            Route::Release(Digit::Minor) => write!(f, "non production"),
            Route::Release(Digit::Patch) => write!(f, "initial development"),
        }
    }
}

#[cfg(test)]
mod test {

    use crate::version::{PreReleaseType, Semantic};

    use super::{Digit, Route};
    use rstest::rstest;

    #[rstest]
    #[case::pre_release(Route::PreRelease(PreReleaseType::Alpha), "Alpha pre release")]
    #[case::initial(Route::Release(Digit::Patch), "initial development")]
    #[case::non_production(Route::Release(Digit::Minor), "non production")]
    #[case::production(Route::Release(Digit::Major), "production")]
    fn display_value(#[case] test: Route, #[case] expected: &str) {
        assert_eq!(expected, test.to_string().as_str());
    }

    #[rstest]
    #[case::initial("0", "0", "9", "", Route::Release(Digit::Patch))]
    #[case::non_production("0", "7", "9", "", Route::Release(Digit::Minor))]
    #[case::pre_release("1", "0", "0", "alpha.1", Route::PreRelease(PreReleaseType::Alpha))]
    #[case::production("1", "0", "5", "", Route::Release(Digit::Major))]
    fn calculate_route(
        #[case] major: &str,
        #[case] minor: &str,
        #[case] patch: &str,
        #[case] pre_release: &str,
        #[case] expected: Route,
    ) {
        let version = Semantic::new(major, minor, patch, pre_release, "");

        let test = Route::calculate(&version);

        assert_eq!(expected, test);
    }
}
