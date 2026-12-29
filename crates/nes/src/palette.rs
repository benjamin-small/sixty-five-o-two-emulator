//! The colors the video chip can show.

/// The 64 colors, worked out from the signal the real chip sends to a television.
/// How they look differs from one television to the next.
const PLAIN: [[u8; 3]; 64] = [
    [93, 93, 93],
    [0, 37, 143],
    [14, 13, 181],
    [55, 0, 176],
    [91, 0, 131],
    [111, 0, 60],
    [109, 2, 0],
    [84, 23, 0],
    [46, 47, 0],
    [6, 68, 0],
    [0, 79, 0],
    [0, 76, 3],
    [0, 60, 75],
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
    [168, 168, 168],
    [9, 88, 237],
    [56, 53, 255],
    [114, 27, 255],
    [166, 14, 221],
    [194, 18, 121],
    [190, 37, 19],
    [156, 68, 0],
    [101, 104, 0],
    [44, 134, 0],
    [1, 148, 0],
    [0, 144, 38],
    [0, 122, 143],
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
    [255, 255, 255],
    [81, 171, 255],
    [135, 133, 255],
    [198, 103, 255],
    [252, 88, 255],
    [255, 92, 206],
    [255, 114, 94],
    [242, 149, 10],
    [184, 187, 0],
    [122, 219, 0],
    [72, 234, 23],
    [46, 230, 115],
    [50, 206, 228],
    [70, 70, 70],
    [0, 0, 0],
    [0, 0, 0],
    [255, 255, 255],
    [181, 220, 255],
    [205, 204, 255],
    [232, 191, 255],
    [254, 184, 255],
    [255, 186, 235],
    [255, 196, 187],
    [250, 211, 148],
    [226, 227, 127],
    [199, 240, 129],
    [177, 247, 154],
    [166, 245, 196],
    [167, 235, 244],
    [176, 176, 176],
    [0, 0, 0],
    [0, 0, 0],
];

/// The red, green and blue of every color: the 64 as they are, then the same with
/// each of the seven ways a program can emphasize red, green and blue.
pub static PALETTE: [[u8; 3]; 512] = {
    let mut all = [[0; 3]; 512];
    let mut at = 0;
    while at < 512 {
        let emphasized = at >> 6;
        let mut channel = 0;
        while channel < 3 {
            let level = PLAIN[at & 63][channel] as u32;
            // To emphasize a color, the chip makes the other ones darker.
            let is_darker = emphasized != 0 && (emphasized >> channel & 1 == 0 || emphasized == 7);
            all[at][channel] = (if is_darker { level * 3 / 4 } else { level }) as u8;
            channel += 1;
        }
        at += 1;
    }
    all
};
