pub fn quickSort(fit: &mut Vec<f32>, input: &mut Vec<i32>, length: i32) {
    // sorts input indices based on values in fit
    let len = length as usize;
    if len <= 1 {
        return;
    }
    input[..len].sort_by(|&a, &b| {
        fit[a as usize]
            .partial_cmp(&fit[b as usize])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
}