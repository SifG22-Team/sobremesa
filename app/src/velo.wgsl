// Desenfoca lo que queda detrás de los paneles: primero se reduce y luego se difumina a lo ancho y a lo alto.

struct Paso { salto: vec2f, _hueco: vec2f }
@group(0) @binding(0) var<uniform> c: Paso;
@group(0) @binding(1) var suave: sampler;
@group(0) @binding(2) var imagen: texture_2d<f32>;

struct Sale { @builtin(position) pos: vec4f, @location(0) uv: vec2f }

@vertex fn vertice(@builtin(vertex_index) i: u32) -> Sale {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return Sale(vec4f(uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0), uv);
}

@fragment fn reducir(e: Sale) -> @location(0) vec4f {
    var suma = vec4f(0.0);
    for (var i = 0; i < 16; i++) {
        let en = (vec2f(f32(i & 3), f32(i >> 2u)) - 1.5) * 1.6;
        suma += textureSampleLevel(imagen, suave, e.uv + en * c.salto, 0.0);
    }
    return suma / 16.0;
}

@fragment fn difuminar(e: Sale) -> @location(0) vec4f {
    var suma = vec4f(0.0);
    var pesos = 0.0;
    for (var i = -5; i <= 5; i++) {
        let p = exp(-f32(i * i) / 11.0);
        suma += textureSampleLevel(imagen, suave, e.uv + f32(i) * 1.35 * c.salto, 0.0) * p;
        pesos += p;
    }
    return suma / pesos;
}
