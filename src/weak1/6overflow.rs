fn main() {}

pub fn add_u8_checked(a: u8, b: u8) -> Option<u8> {
    if a > u8::MAX - b {
        return None
    }

    Some(a + b)
}

pub fn add_u8_wrapping(a: u8, b: u8) -> u8 {
    ((a as u16) + (b as u16)) as u8
}

pub fn add_u_8_saturating_add(a: u8, b: u8) -> u8 {
    if a > u8::MAX - b {
        return u8::MAX
    }

    a + b
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_unsigned_overflow_modes() {
        assert_eq!(add_u8_checked(1, 2), Some(3));
        assert_eq!(add_u8_checked(255, 1), None);

        assert_eq!(add_u8_wrapping(255, 2), 1);
        assert_eq!(add_u8_wrapping(255, 255), 254);
        assert_eq!(add_u8_wrapping(10, 1), 11);


        assert_eq!(add_u_8_saturating_add(255, 1), 255);
        assert_eq!(add_u_8_saturating_add(254, 1), 255);
        assert_eq!(add_u_8_saturating_add(10, 1), 11);
    }
}