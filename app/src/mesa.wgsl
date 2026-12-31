// La mesa. Se pinta una vez por tamaño y cada vez que crece la luz: `avance` va de 0 a 1 con las cartas colocadas.
// Con `detalle` bajo sale lisa y sirve de cristal esmerilado para la barra.

struct Fondo { detalle: f32, avance: f32, proporcion: f32, mesa: f32 }
@group(0) @binding(0) var<uniform> c: Fondo;

struct Sale { @builtin(position) pos: vec4f, @location(0) uv: vec2f }

@vertex fn vertice(@builtin(vertex_index) i: u32) -> Sale {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return Sale(vec4f(uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0), uv);
}

fn azar(p: vec2i) -> f32 {
    var h = u32(p.x) * 0x9E3779B1u ^ u32(p.y) * 0x85EBCA77u;
    h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
    h = (h ^ (h >> 12u)) * 0x297A2D39u;
    return f32(h ^ (h >> 15u)) / 4294967295.0;
}

fn ruido(p: vec2f) -> f32 {
    let i = vec2i(floor(p));
    let f = fract(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    return mix(mix(azar(i), azar(i + vec2i(1, 0)), u.x), mix(azar(i + vec2i(0, 1)), azar(i + vec2i(1, 1)), u.x), u.y);
}

fn capas(q: vec2f, n: i32) -> f32 {
    var p = q;
    var suma = 0.0;
    var peso = 0.5;
    for (var k = 0; k < n; k++) {
        suma += peso * ruido(p);
        p = mat2x2f(1.62, 1.18, -1.18, 1.62) * p + vec2f(9.2, 3.7);
        peso *= 0.5;
    }
    return suma;
}

// El foco que cuelga sobre la mesa.
fn foco(p: vec2f) -> f32 {
    let d = (p - vec2f(0.0, 0.36)) * vec2f(0.80, 1.12);
    return exp(-dot(d, d) * mix(2.7, 2.0, c.avance));
}

fn raya(d: f32, ancho: f32) -> f32 {
    return 1.0 - smoothstep(ancho * 0.4, ancho, abs(d));
}

// Una onda cerrada alrededor del centro. Se divide por lo inclinada que va para que la línea no engorde.
fn onda(r: f32, a: f32, radio: f32, alto: f32, puntas: f32, fase: f32, ancho: f32) -> f32 {
    let d = r - radio - alto * cos(a * puntas + fase);
    let cuesta = alto * puntas * sin(a * puntas + fase) / max(r, 0.02);
    return raya(d / sqrt(1.0 + cuesta * cuesta), ancho);
}

// El mismo trenzado que llevan los dorsos, grabado en la tela.
fn dibujo(p: vec2f) -> f32 {
    let q = p - vec2f(0.0, 0.52);
    let r = length(q);
    let a = atan2(q.y, q.x);
    var h = raya(r - 0.430, 0.0045) + raya(r - 0.418, 0.0022) + raya(r - 0.236, 0.0028) + raya(r - 0.096, 0.0028);
    for (var k = 0; k < 4; k++) {
        let f = f32(k) * 1.5708;
        h = max(h, onda(r, a, 0.327, 0.076, 12.0, f, 0.0034));
        h = max(h, onda(r, a, 0.166, 0.056, 8.0, f, 0.0032));
    }
    h = max(h, onda(r, a, 0.446, 0.009, 60.0, 0.0, 0.0028));
    h = max(h, onda(r, a, 0.056, 0.026, 6.0, 0.0, 0.0032));
    return min(h, 1.0);
}

fn tapete(p: vec2f, px: vec2f, l: f32) -> vec3f {
    var col = mix(vec3f(0.004, 0.040, 0.030), vec3f(0.030, 0.330, 0.190), l) + vec3f(0.10, 0.15, 0.04) * l * l * l;
    if c.detalle > 1.0 {
        let e = 0.0016;
        let relieve = dibujo(p + vec2f(-e, -e)) - dibujo(p + vec2f(e, e));
        col *= 1.0 + relieve * 0.15 - dibujo(p) * 0.05;
        let hebra = ruido(px * vec2f(0.85, 0.11)) + ruido(px * vec2f(0.11, 0.85) + 40.0) - 1.0;
        col *= 1.0 + hebra * 0.20 + (azar(vec2i(px)) - 0.5) * 0.13 + (capas(p * 5.0, 3) - 0.44) * 0.14;
    }
    return col;
}

fn aurora(p: vec2f, l: f32) -> vec3f {
    var col = mix(vec3f(0.002, 0.010, 0.040), vec3f(0.006, 0.150, 0.400), l) + vec3f(0.02, 0.16, 0.20) * l * l;
    for (var i = 0; i < 6; i++) {
        let f = f32(i);
        let y = 0.16 + 0.135 * f + 0.150 * sin(p.x * (1.25 + 0.17 * f) + f * 1.35 + 0.4) + 0.045 * sin(p.x * 3.3 - f * 2.1);
        let d = p.y - y;
        // Canto afilado por arriba y un velo largo que cae.
        let velo = smoothstep(-0.0035, 0.0005, d) * exp(-max(d, 0.0) / (0.075 + 0.018 * f));
        let filo = exp(-pow(d / 0.0035, 2.0));
        let fuerza = 0.30 + 0.70 * pow(0.5 + 0.5 * sin(p.x * 1.7 + f * 2.4), 2.0);
        let tono = mix(vec3f(0.05, 0.62, 0.95), vec3f(0.10, 0.92, 0.68), 0.5 + 0.5 * sin(f * 1.9 + p.x * 1.2));
        col += tono * (velo * 0.26 + filo * 0.22) * fuerza * (0.25 + 0.95 * l);
    }
    return col;
}

fn caoba(p: vec2f, px: vec2f, l: f32) -> vec3f {
    let onda = capas(vec2f(p.x * 0.9 + 3.0, p.y * 2.6), 3);
    let fina = capas(vec2f(p.x * 2.2, p.y * 46.0 + onda * 14.0), 4);
    let veta = 0.5 + 0.5 * sin(p.y * 34.0 + onda * 26.0 + fina * 3.0);
    let poro = smoothstep(0.62, 0.90, ruido(vec2f(px.x * 0.018, px.y * 0.62 + onda * 30.0)));
    var madera = mix(vec3f(0.150, 0.036, 0.018), vec3f(0.460, 0.160, 0.068), veta * 0.50 + fina * 0.62);
    if c.detalle > 1.0 { madera *= 1.0 - poro * 0.30; }
    // El barniz devuelve la luz del foco.
    let brillo = exp(-pow((p.y - 0.30 - 0.03 * p.x) * 5.0, 2.0) - p.x * p.x * 1.6);
    return madera * mix(0.10, 1.42, l) + vec3f(1.0, 0.80, 0.58) * brillo * 0.09;
}

// Terciopelo con un damasco que apenas se ve: el pelo va hacia otro lado en el dibujo y devuelve más luz.
fn damasco(p: vec2f) -> f32 {
    let q = p * 7.0;
    let fila = floor(q.y);
    let casilla = vec2f(fract(q.x + 0.5 * (fila - 2.0 * floor(fila * 0.5))) - 0.5, fract(q.y) - 0.5);
    let a = atan2(casilla.x, casilla.y);
    let r = length(casilla * vec2f(1.0, 0.72));
    let hoja = r - 0.30 * (0.55 + 0.45 * pow(abs(cos(a * 2.0)), 0.7));
    let nervio = r - 0.13 * (0.6 + 0.4 * cos(a * 6.0));
    let marco = abs(abs(casilla.x) + abs(casilla.y) - 0.47) - 0.018;
    return max(smoothstep(0.012, -0.012, hoja) * smoothstep(-0.012, 0.012, nervio), smoothstep(0.010, -0.010, marco));
}

fn terciopelo(p: vec2f, px: vec2f, l: f32) -> vec3f {
    // Ondas anchas de la tela al caer.
    let onda = capas(vec2f(p.x * 1.6 + p.y * 0.7, p.y * 0.9 - p.x * 0.4) + 5.0, 3) - 0.44;
    var col = mix(vec3f(0.050, 0.002, 0.012), vec3f(0.500, 0.026, 0.078), l * (1.0 + onda * 0.9)) + vec3f(0.26, 0.07, 0.07) * l * l * l;
    if c.detalle > 1.0 {
        col *= 1.0 + (damasco(p) - 0.35) * 0.30;
        col *= 1.0 + (azar(vec2i(px)) - 0.5) * 0.16 + (ruido(px * 0.45) - 0.5) * 0.14;
    }
    return col;
}

fn piedra(p: vec2f) -> f32 {
    let torcido = p + 0.42 * vec2f(capas(p * 1.7 + 3.1, 4), capas(p * 1.7 + 8.4, 4));
    return capas(torcido * 1.9, 5) - 0.47;
}

// Una grieta fina: se mide la distancia de verdad a la línea, para que no se emborrone donde el ruido es llano.
fn vetas(p: vec2f, ancho: f32) -> f32 {
    let e = 0.004;
    let v = piedra(p);
    let cuesta = length(vec2f(piedra(p + vec2f(e, 0.0)) - v, piedra(p + vec2f(0.0, e)) - v)) / e;
    let d = abs(v) / max(cuesta, 0.55);
    return exp(-pow(d / ancho, 1.1)) * smoothstep(0.10, 0.75, cuesta);
}

fn marmol(p: vec2f, l: f32) -> vec3f {
    let nube = capas(p * 1.5 + 2.0, 5);
    var col = mix(vec3f(0.010, 0.011, 0.014), vec3f(0.150, 0.152, 0.168), nube * nube * 1.6) * (0.22 + 1.05 * l);
    let blanca = vetas(p * vec2f(1.0, 1.25) + 4.7, 0.0050);
    col += vec3f(0.62, 0.62, 0.66) * blanca * 0.24 * (0.15 + l);
    let grande = vetas(p.yx * vec2f(0.75, 0.62) + 1.3, 0.0038);
    let oro = mix(vec3f(0.62, 0.36, 0.10), vec3f(1.0, 0.83, 0.48), ruido(p * 22.0));
    col = mix(col, oro * (0.14 + 1.05 * l), clamp(grande * 1.25, 0.0, 1.0) * 0.86);
    // Pulido: el foco se refleja en la piedra.
    let d = (p - vec2f(0.0, 0.24)) * vec2f(1.0, 2.6);
    return col + vec3f(0.80, 0.86, 1.0) * exp(-dot(d, d) * 9.0) * 0.060;
}

fn arcoiris(t: f32) -> vec3f {
    let x = clamp(t, 0.0, 1.0);
    return clamp(vec3f(1.5 - abs(x * 4.0 - 0.6), 1.45 - abs(x * 4.0 - 1.9), 1.5 - abs(x * 4.0 - 3.2)), vec3f(0.0), vec3f(1.0))
        + vec3f(0.28, 0.0, 0.30) * smoothstep(0.80, 1.0, x);
}

// Láminas de cristal oscuro; un rayo blanco entra por la izquierda y sale abierto en colores.
fn prisma(p: vec2f, l: f32) -> vec3f {
    var col = mix(vec3f(0.010, 0.010, 0.026), vec3f(0.092, 0.098, 0.190), l);
    for (var i = 0; i < 5; i++) {
        let f = f32(i);
        let a = 0.55 + f * 0.62;
        let d = p.x * cos(a) + (p.y - 0.46) * sin(a) + 0.34 * sin(f * 2.3 + 0.6);
        col *= 1.0 + 0.20 * (smoothstep(-0.0015, 0.0015, d) - 0.5);
        col += vec3f(0.50, 0.62, 1.0) * exp(-pow(d / 0.0022, 2.0)) * 0.080 * (0.2 + l);
    }
    // Cruza por abajo, donde casi nunca hay cartas.
    let foco_en = vec2f(-0.34, 0.70);
    let v = p - foco_en;
    let r = length(v);
    // Entra…
    let entra = v.y - v.x * 0.34;
    col += vec3f(0.92, 0.96, 1.0) * (exp(-pow(entra / 0.0042, 2.0)) * 0.75 + exp(-pow(entra / 0.028, 2.0)) * 0.16)
        * smoothstep(0.012, -0.012, v.x) * (0.35 + 0.65 * exp(-r * 1.2));
    // …y sale.
    let a = atan2(v.y, v.x);
    let t = (a + 0.17) / 0.50;
    let abanico = smoothstep(-0.12, 0.10, t) * smoothstep(1.12, 0.90, t) * smoothstep(-0.01, 0.05, v.x);
    col += arcoiris(t) * abanico * (0.52 * exp(-r * 1.25) + 0.05);
    return col + vec3f(0.85, 0.92, 1.0) * (exp(-dot(v, v) * 1400.0) * 0.65 + exp(-dot(v, v) * 60.0) * 0.12);
}

@fragment fn pintar(e: Sale) -> @location(0) vec4f {
    let p = vec2f((e.uv.x - 0.5) * c.proporcion, e.uv.y);
    let l = foco(p);
    var col: vec3f;
    switch i32(c.mesa) {
        case 0: { col = tapete(p, e.pos.xy, l); }
        case 1: { col = aurora(p, l); }
        case 2: { col = caoba(p, e.pos.xy, l); }
        case 3: { col = terciopelo(p, e.pos.xy, l); }
        case 4: { col = marmol(p, l); }
        default: { col = prisma(p, l); }
    }
    col *= 1.0 + 0.22 * c.avance;
    // Se oscurece hacia las esquinas y se comprime lo muy claro.
    let q = e.uv * (1.0 - e.uv.yx);
    col *= 0.42 + 0.58 * pow(clamp(q.x * q.y * 18.0, 0.0, 1.0), 0.32);
    col = col / (1.0 + max(max(col.r, max(col.g, col.b)) - 0.75, 0.0));
    return vec4f(clamp(col, vec3f(0.0), vec3f(1.0)) + (azar(vec2i(e.pos.xy) + 77) - 0.5) / 200.0, 1.0);
}
