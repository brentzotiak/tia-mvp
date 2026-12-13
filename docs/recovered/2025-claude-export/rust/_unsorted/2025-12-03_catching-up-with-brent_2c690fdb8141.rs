struct SoundRotation {
    category: String,          // "mountain", "ocean", "forest"
    variants: Vec<String>,     // ["mountain_v1", "mountain_v2", "mountain_v3"]
    current_index: usize,
}

impl SoundRotation {
    fn get_next_variant(&mut self) -> String {
        let sound = self.variants[self.current_index].clone();
        self.current_index = (self.current_index + 1) % self.variants.len();
        sound
    }
}

// Usage in consultation:
// User needs "mountain" setting
// Canister rotates through mountain_v1, mountain_v2, mountain_v3
// Same therapeutic quality, different sonic character each time
