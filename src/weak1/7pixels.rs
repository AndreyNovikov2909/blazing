fn main() {
    let image = [
        "..####..",
        ".#....#.",
        "#.#..#.#",
        "#..##..#",
        "#......#",
        "#.#..#.#",
        ".#....#.",
        "..####..",
    ];

    let binary_map = parse_bitmap_8x8(&image);
    println!("bitmap");
    for v in binary_map {
        println!("{:08b}", v)
    }

    println!("\nsource image:");
    let image = render_bitmap_8x8(&binary_map);
    for v in image {
        println!("{}", v)
    }

    let inverted = render_bitmap_8x8(&invert_bitmap_8x8(&binary_map));
    println!("\ninverted image:");
    for v in inverted {
        println!("{}", v)
    }
}

fn parse_bitmap_8x8(image: &[&str; 8]) -> [u8; 8] {
    let mut res: [u8; 8] = [0; 8];


    for (i, line) in image.iter().enumerate() {
        let value = &mut res[i];

        for (j, char) in line.chars().enumerate() {
            if '#' == char {
                *value |= 1 << 7 - j;
                continue
            }
        }
    }

    res
}

fn render_bitmap_8x8(binary_map: &[u8; 8]) -> Vec<String> {
    binary_map
        .iter()
        .map(|&b| {
            (0..8)
                .rev()
                .map(|i| {
                    let bit = (b >> i) & 1;
                    if bit == 1 {
                        '#'
                    } else {
                        '.'
                    }
                }).collect()
        }).collect()
}

fn invert_bitmap_8x8(binary_map: &[u8; 8]) -> [u8; 8] {
    let mask: u8 = 0b11111111;
    let mut res: [u8; 8] = [0; 8];

    for i in &mut (0..binary_map.len()) {
        res[i] = binary_map[i] ^ mask
    }

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invert_bitmap() {
        let image: [&str; 8] = [
            "####....",
            "####....",
            "####....",
            "####....",
            "####....",
            "####....",
            "####....",
            "####....",
        ];

        let parsed = parse_bitmap_8x8(&image);
        let inverted = invert_bitmap_8x8(&parsed);
        let rendered = render_bitmap_8x8(&inverted);

        let inverted_image: [&str; 8] = [
            "....####",
            "....####",
            "....####",
            "....####",
            "....####",
            "....####",
            "....####",
            "....####",
        ];

        for (a, e) in rendered.iter().zip(inverted_image.iter()) {
            assert_eq!(a, e);
        }
    }
}