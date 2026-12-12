#[derive(Debug, Clone)]
pub enum ComputeOperation {
    VectorAdd {
        lhs: Vec<f32>,
        rhs: Vec<f32>,
    },
}
