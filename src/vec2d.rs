use std::{
    fmt::{self, Display},
    marker::PhantomData,
    ops::{Add, Sub},
};

// PhantomData use is just to avoid callers skipping new :)
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub struct Vec2D {
    pub x: i64,
    pub y: i64,
    _phantom: PhantomData<()>,
}

impl Vec2D {
    pub fn new(x: i64, y: i64) -> Self {
        Vec2D {
            x,
            y,
            _phantom: PhantomData,
        }
    }

    pub fn zero() -> Self {
        Vec2D::new(0, 0)
    }

    pub fn rotate90(&self) -> Self {
        Vec2D::new(-self.y, self.x)
    }
}

impl Display for Vec2D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Add for Vec2D {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x.strict_add(rhs.x), self.y.strict_add(rhs.y))
    }
}

impl Sub for Vec2D {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x.strict_sub(rhs.x), self.y.strict_sub(rhs.y))
    }
}

impl From<(i64, i64)> for Vec2D {
    fn from(value: (i64, i64)) -> Self {
        Vec2D::new(value.0, value.1)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Bounds2D {
    pub min: Vec2D,
    pub max: Vec2D,
    _phantom: PhantomData<()>,
}

impl Bounds2D {
    pub fn new(min: Vec2D, max: Vec2D) -> Self {
        assert!(
            min.x <= max.x && min.y <= max.y,
            "Cannot have min={min} and max={max}"
        );

        Bounds2D {
            min,
            max,
            _phantom: PhantomData,
        }
    }

    pub fn from_origin(max: Vec2D) -> Self {
        Self::new(Vec2D::zero(), max)
    }

    pub fn contains(&self, v: Vec2D) -> bool {
        self.min.x <= v.x && self.max.x > v.x && self.min.y <= v.y && self.max.y > v.y
    }
}

impl Display for Bounds2D {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}..{})", self.min, self.max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vec2d_add() {
        assert_eq!(Vec2D::new(1, 3) + Vec2D::new(3, 1), Vec2D::new(4, 4));
        assert_eq!(Vec2D::new(-1, 3) + Vec2D::new(-3, -1), Vec2D::new(-4, 2));
    }

    #[test]
    fn vec2d_rotate90() {
        // Remember that Y is down in our coordinate system
        assert_eq!(Vec2D::new(5, 1).rotate90(), Vec2D::new(-1, 5));
        assert_eq!(Vec2D::new(-1, 5).rotate90(), Vec2D::new(-5, -1));
        assert_eq!(Vec2D::new(-5, -1).rotate90(), Vec2D::new(1, -5));
        assert_eq!(Vec2D::new(1, -5).rotate90(), Vec2D::new(5, 1));
    }

    #[test]
    #[should_panic]
    fn bounds2d_validates() {
        Bounds2D::new(Vec2D::zero(), Vec2D::new(-1, 0));
    }

    #[test]
    fn bounds2d_within() {
        let bounds = Bounds2D::new(Vec2D::new(-2, -3), Vec2D::new(4, 12));

        for x in -2..4 {
            for y in -3..12 {
                assert!(bounds.contains(Vec2D::new(x, y)));
            }
        }
    }

    #[test]
    fn bounds2d_outwith() {
        let bounds = Bounds2D::new(Vec2D::new(-2, -3), Vec2D::new(4, 12));

        for example in &[
            Vec2D::new(-3, -3),
            Vec2D::new(-2, -4),
            Vec2D::new(4, 11),
            Vec2D::new(3, 12),
        ] {
            assert!(
                !bounds.contains(*example),
                "expected {example} to not be within {bounds}"
            );
        }
    }
}
