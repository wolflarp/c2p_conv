pub const MAX_RESOLUTION: [usize; 2] = [310, 401];

pub fn resize_to_bounds(rgb565: &[u8], src_size: [usize; 2]) -> (Vec<u8>, [usize; 2]) {
    if src_size[0] <= MAX_RESOLUTION[0] && src_size[1] <= MAX_RESOLUTION[1] {
        return (rgb565.to_vec(), src_size);
    }

    let mut out = vec![0; MAX_RESOLUTION[0] * MAX_RESOLUTION[1] * 2];

    let scale_x = src_size[0] as f32 / MAX_RESOLUTION[0] as f32;
    let scale_y = src_size[1] as f32 / MAX_RESOLUTION[1] as f32;

    for y in 0..MAX_RESOLUTION[1] {
        for x in 0..MAX_RESOLUTION[0] {
            let src_x = ((x as f32 * scale_x) as usize).min(src_size[0] - 1);
            let src_y = ((y as f32 * scale_y) as usize).min(src_size[1] - 1);

            let src_i = (src_x + src_y * src_size[0]) * 2;
            let dst_i = (x + y * MAX_RESOLUTION[0]) * 2;

            out[dst_i..dst_i + 2]
                .copy_from_slice(&rgb565[src_i..src_i + 2]);
        }
    }

    (out, MAX_RESOLUTION)
}