struct InputBuffer {
    values: array<f32>,
};

@group(0) @binding(0)
var<storage, read> lhs: InputBuffer;

@group(0) @binding(1)
var<storage, read> rhs: InputBuffer;

@group(0) @binding(2)
var<storage, read_write> output: InputBuffer;

@compute @workgroup_size(64)
fn vector_add(@builtin(global_invocation_id) id: vec3<u32>) {
    let index = id.x;

    if (index >= arrayLength(&output.values)) {
        return;
    }

    output.values[index] = lhs.values[index] + rhs.values[index];
}
