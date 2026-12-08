#[derive(Debug, Clone, Copy)]
pub struct MotionConfig {
    // Transition durations (seconds)
    pub transition_fast: f32,
    pub transition: f32,
    pub transition_pop: f32,

    // Animation durations (seconds)
    pub pop_in: f32,
    pub pop: f32,
    pub press: f32,

    // Interaction scales
    pub hover_scale: f32,
    pub press_scale: f32,
    pub selected_scale: f32,
    pub pop_scale: f32,
}

impl Default for MotionConfig {
    fn default() -> Self {
        Self {
            transition_fast: 0.120,
            transition: 0.180,
            transition_pop: 0.220,

            pop_in: 0.260,
            pop: 0.180,
            press: 0.100,

            hover_scale: 1.015,
            press_scale: 0.970,
            selected_scale: 1.012,
            pop_scale: 1.025,
        }
    }
}
