// La mesa. Se pinta una vez por tamaño y cada vez que crece la luz: `avance` va de 0 a 1 con las cartas colocadas.
// Con `detalle` bajo sale lisa y sirve de cristal esmerilado para la barra.

struct Fondo { detalle: f32, avance: f32, proporcion: f32, mesa: f32 }
@group(0) @binding(0) var<uniform> c: Fondo;

struct Sale { @builtin(position) pos: vec4f, @location(0) uv: vec2f }

@vertex fn vertice(@builtin(vertex_index) i: u32) -> Sale {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return Sale(vec4f(uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0), uv);
}

// Con `pow` y un número negativo, cada gráfica hace lo que quiere.
fn cuad(x: f32) -> f32 { return x * x; }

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

// Un paño de mesa de juego: fibras cortas y apelmazadas que cogen la luz de arriba a la izquierda.
fn fieltro(p: vec2f, px: vec2f, l: f32, hondo: vec3f, claro: vec3f) -> vec3f {
    var col = mix(hondo, claro, l) + claro * vec3f(0.55, 0.20, 0.45) * l * l * l * 0.35;
    if c.detalle > 1.0 {
        let q = px * 0.155;
        let bulto = capas(q, 2) - capas(q + vec2f(0.34, 0.34), 2);
        let fibra = ruido(px * vec2f(0.95, 0.21)) + ruido(px * vec2f(0.21, 0.95) + 40.0) - 1.0;
        col *= 1.0 + bulto * 0.34 + fibra * 0.11 + (azar(vec2i(px)) - 0.5) * 0.085 + (capas(p * 4.0, 3) - 0.44) * 0.10;
    }
    return col;
}

// Una estera de junco al sol: tiras finas que pasan unas por encima de otras, en diagonal, cada una con su tono.
fn estera(p: vec2f, foco: f32) -> vec3f {
    let l = mix(0.34, 1.0, foco);
    let base = mix(vec3f(0.130, 0.080, 0.170), vec3f(0.430, 0.310, 0.540), l);
    if c.detalle <= 1.0 { return base * 0.86; }
    let q = mat2x2f(0.7071, 0.7071, -0.7071, 0.7071) * p * 118.0;
    let casilla = floor(q);
    let f = fract(q);
    let suma = casilla.x + casilla.y;
    let tumbada = suma - 2.0 * floor(suma * 0.5) < 0.5;
    let largo = select(f.y, f.x, tumbada);
    let ancho = select(f.x, f.y, tumbada);
    let tira = select(vec2i(i32(casilla.x), 901), vec2i(i32(casilla.y), 77), tumbada);
    let alto = sqrt(max(1.0 - cuad(ancho * 2.0 - 1.0), 0.0)) * (0.55 + 0.45 * sin(largo * 3.1416));
    let sigue = select(q.y, q.x, tumbada);
    let fibra = ruido(vec2f(ancho * 4.0 + f32(tira.x) * 7.3, sigue * 0.45)) - 0.5;
    let tono = azar(tira) - 0.5;
    var col = base * (0.86 + 0.13 * alto + select(-0.030, 0.030, tumbada) + fibra * 0.09 + tono * 0.05);
    col += base * vec3f(0.08, 0.0, 0.05) * tono;
    // Manchas grandes, de lo que ha vivido.
    return col * (1.0 + (capas(p * 2.3 + 4.0, 4) - 0.46) * 0.34);
}

// Una noche con cortinas de luz: verdes por abajo, violetas por arriba, hechas de rayos que suben.
fn aurora(p: vec2f, l: f32) -> vec3f {
    var col = mix(vec3f(0.006, 0.020, 0.036), vec3f(0.020, 0.090, 0.118), l);
    if c.detalle > 1.0 {
        let q = p * 74.0;
        let casilla = vec2i(floor(q));
        let centro = vec2f(azar(casilla + 11), azar(casilla + 37)) * 0.6 + 0.2;
        let brilla = smoothstep(0.985, 1.0, azar(casilla));
        col += vec3f(0.75, 0.88, 1.0) * brilla * smoothstep(0.085, 0.0, length(fract(q) - centro)) * (0.9 - 0.6 * p.y);
    }
    for (var i = 0; i < 3; i++) {
        let f = f32(i);
        let canto = 0.40 + 0.21 * f + 0.10 * sin(p.x * 1.9 + f * 2.3 + 0.6) + 0.035 * sin(p.x * 5.3 - f * 1.1);
        let d = canto - p.y;
        let rayo = ruido(vec2f(p.x * 15.0 + f * 9.0 + d * 1.4, f * 3.1 + 0.5));
        let fino = ruido(vec2f(p.x * 62.0 + f * 31.0 + d * 2.0, f * 1.7 + 7.5));
        let velo = smoothstep(-0.018, 0.035, d) * exp(-max(d, 0.0) / (0.085 + 0.17 * rayo));
        let tono = mix(vec3f(0.08, 0.80, 0.40), vec3f(0.44, 0.16, 0.74), smoothstep(0.03, 0.30, d));
        col += tono * velo * (0.30 + 0.70 * rayo) * (0.70 + 0.30 * fino) * 0.74 * (0.38 + 0.80 * l);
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
    let brillo = exp(-cuad((p.y - 0.30 - 0.03 * p.x) * 5.0) - p.x * p.x * 1.6);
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
        col += vec3f(0.50, 0.62, 1.0) * exp(-cuad(d / 0.0022)) * 0.080 * (0.2 + l);
    }
    // Cruza por abajo, donde casi nunca hay cartas.
    let foco_en = vec2f(-0.34, 0.70);
    let v = p - foco_en;
    let r = length(v);
    // Entra…
    let entra = v.y - v.x * 0.34;
    col += vec3f(0.92, 0.96, 1.0) * (exp(-cuad(entra / 0.0042)) * 0.75 + exp(-cuad(entra / 0.028)) * 0.16)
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
        case 0: { col = fieltro(p, e.pos.xy, l, vec3f(0.004, 0.118, 0.036), vec3f(0.040, 0.520, 0.200)); }
        case 1: { col = aurora(p, l); }
        case 2: { col = caoba(p, e.pos.xy, l); }
        case 3: { col = terciopelo(p, e.pos.xy, l); }
        case 4: { col = marmol(p, l); }
        case 5: { col = prisma(p, l); }
        case 6: { col = estera(p, l); }
        default: { col = fieltro(p, e.pos.xy, l, vec3f(0.004, 0.050, 0.150), vec3f(0.050, 0.300, 0.620)); }
    }
    col *= 1.0 + 0.22 * c.avance;
    // Se oscurece hacia las esquinas y se comprime lo muy claro.
    let q = e.uv * (1.0 - e.uv.yx);
    // La estera es clara: está al sol, no debajo de una lámpara.
    col *= 1.0 - select(0.58, 0.36, c.mesa == 6.0) * (1.0 - pow(clamp(q.x * q.y * 18.0, 0.0, 1.0), 0.32));
    col = col / (1.0 + max(max(col.r, max(col.g, col.b)) - 0.75, 0.0));
    return vec4f(clamp(col, vec3f(0.0), vec3f(1.0)) + (azar(vec2i(e.pos.xy) + 77) - 0.5) / 200.0, 1.0);
}
