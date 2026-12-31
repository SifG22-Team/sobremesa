// Todo lo que va encima de la mesa. Cada pieza es un rectángulo; `clase` dice cómo se pinta.

struct Mundo { tam: vec2f, luz: vec2f, ancho: f32, avance: f32, escala: f32, _hueco: f32 }
@group(0) @binding(0) var<uniform> m: Mundo;
@group(0) @binding(1) var suave: sampler;
@group(0) @binding(2) var mesa: texture_2d<f32>;
@group(0) @binding(3) var velo: texture_2d<f32>;
@group(0) @binding(4) var cartas: texture_2d<f32>;
@group(0) @binding(5) var letras: texture_2d<f32>;
@group(0) @binding(6) var muestras: texture_2d<f32>;

const MESA = 0u;
const SOMBRA = 1u;
const CARA = 2u;
const DORSO = 3u;
const HUECO = 4u;
const LETRA = 5u;
const BARRA = 6u;
const DIBUJO = 7u;
const CHISPA = 8u;
const MUESTRA = 9u;
const LISO = 10u;

struct Pieza {
    @location(0) centro: vec2f,
    @location(1) medio: vec2f,
    @location(2) uv: vec4f,
    @location(3) tinte: vec4f,
    // clase, radio (o borrosidad), giro, vuelta
    @location(4) forma: vec4f,
    // opacidad y realce; en BARRA es lo oscuro que es el cristal y en LISO el grosor, si solo se pinta el borde
    @location(5) extra: vec4f,
}

struct Sale {
    @builtin(position) pos: vec4f,
    @location(0) p: vec2f,
    @location(1) @interpolate(flat) medio: vec2f,
    @location(2) @interpolate(flat) uv: vec4f,
    @location(3) @interpolate(flat) tinte: vec4f,
    @location(4) @interpolate(flat) forma: vec4f,
    @location(5) @interpolate(flat) extra: vec4f,
}

@vertex fn vertice(@builtin(vertex_index) i: u32, z: Pieza) -> Sale {
    let esquina = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0 - 1.0;
    let clase = u32(z.forma.x);
    var margen = 0.0;
    if clase == SOMBRA { margen = z.forma.y * 1.5; }
    if clase == CARA || clase == DORSO || clase == HUECO || clase == BARRA || clase == MUESTRA || clase == LISO { margen = 1.5; }
    let p = esquina * (z.medio + margen);
    let q = p * vec2f(z.forma.w, 1.0);
    let s = sin(z.forma.z);
    let k = cos(z.forma.z);
    let en = z.centro + vec2f(q.x * k - q.y * s, q.x * s + q.y * k);
    let pos = vec4f(en / m.tam * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
    return Sale(pos, p, z.medio, z.uv, z.tinte, z.forma, z.extra);
}

fn distancia(p: vec2f, medio: vec2f, r: f32) -> f32 {
    let q = abs(p) - medio + r;
    return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn normal(p: vec2f, medio: vec2f, r: f32) -> vec2f {
    let q = abs(p) - medio + r;
    let lado = select(vec2f(0.0, 1.0), vec2f(1.0, 0.0), q.x > q.y);
    let n = select(lado, normalize(max(q, vec2f(0.0001))), q.x > 0.0 && q.y > 0.0);
    return n * sign(p);
}

fn girar(v: vec2f, a: f32) -> vec2f {
    return vec2f(v.x * cos(a) - v.y * sin(a), v.x * sin(a) + v.y * cos(a));
}

// La misma luz que cae sobre la mesa, para que las cartas estén en ella y no pegadas encima.
fn foco(aqui: vec2f) -> f32 {
    let uv = aqui / m.tam;
    let d = (vec2f((uv.x - 0.5) * m.tam.x / m.tam.y, uv.y) - vec2f(0.0, 0.36)) * vec2f(0.80, 1.12);
    return exp(-dot(d, d) * mix(2.7, 2.0, m.avance));
}

fn mirar(t: texture_2d<f32>, uv: vec2f) -> vec3f {
    return textureSampleLevel(t, suave, uv, 0.0).rgb;
}

@fragment fn pintar(e: Sale) -> @location(0) vec4f {
    let clase = u32(e.forma.x);
    let aqui = e.pos.xy;
    let opaca = e.extra.x;
    if clase == MESA {
        return vec4f(mirar(mesa, aqui / m.tam), 1.0);
    }
    if clase == LETRA {
        let uv = e.uv.xy + e.uv.zw * (e.p / e.medio * 0.5 + 0.5);
        let a = textureSampleLevel(letras, suave, uv, 0.0).a * e.tinte.a * opaca;
        return vec4f(e.tinte.rgb * a, a);
    }
    if clase == DIBUJO {
        let uv = e.uv.xy + e.uv.zw * (e.p / e.medio * 0.5 + 0.5);
        return textureSampleLevel(letras, suave, uv, 0.0) * opaca;
    }
    if clase == CHISPA {
        // Solo suma luz, por eso no tapa.
        let q = length(e.p / e.medio);
        let a = (exp(-q * q * 34.0) + exp(-q * q * 5.0) * 0.30) * (1.0 - smoothstep(0.75, 1.0, q)) * e.tinte.a * opaca;
        return vec4f(e.tinte.rgb * a + vec3f(1.0) * pow(a, 4.0) * 0.5, 0.0);
    }
    if clase == SOMBRA {
        let b = e.forma.y;
        let d = distancia(e.p, e.medio, min(m.ancho * 0.11, min(e.medio.x, e.medio.y)));
        let a = pow(clamp(0.5 - d / (2.6 * b), 0.0, 1.0), 2.0) * e.tinte.a * opaca;
        return vec4f(e.tinte.rgb * a, a);
    }

    let r = e.forma.y;
    let d = distancia(e.p, e.medio, r);
    let cubre = clamp(0.5 - d, 0.0, 1.0) * opaca;
    let n = girar(normal(e.p, e.medio, r) * vec2f(sign(e.forma.w), 1.0), e.forma.z);
    let hacia = m.luz - aqui;
    let raton = exp(-dot(hacia, hacia) / pow(m.ancho * 2.6, 2.0));
    let luz = foco(aqui);
    let brillo = max(dot(n, normalize(vec2f(0.5, 0.30) * m.tam - aqui + vec2f(0.001))), 0.0);

    if clase == HUECO {
        // Hundido en la mesa: sombra por dentro arriba y un filo de luz abajo.
        let dentro = 1.0 - smoothstep(0.0, m.ancho * 0.10, -d);
        let raya = 1.0 - smoothstep(0.4, 1.4, abs(d + 0.8 * m.escala) / m.escala);
        let baja = clamp(n.y, 0.0, 1.0);
        let oscuro = (0.20 + 0.30 * dentro * (1.0 - baja)) * cubre;
        let claro = raya * (0.12 + 0.38 * baja) * (0.35 + 0.65 * luz) * cubre;
        // Encendido: un aro de oro que se derrama hacia dentro.
        let aro = (smoothstep(-m.ancho * 0.030, -m.ancho * 0.012, d) * 0.95 + dentro * 0.30 + 0.06) * e.extra.y * cubre;
        return vec4f(vec3f(1.0, 0.95, 0.82) * claro + vec3f(1.0, 0.76, 0.34) * aro, max(oscuro, max(claro, aro)));
    }
    if clase == LISO {
        var a = cubre * e.tinte.a;
        if e.extra.y > 0.0 { a *= clamp(0.5 + d + e.extra.y, 0.0, 1.0); }
        return vec4f(e.tinte.rgb * a, a);
    }
    if clase == MUESTRA {
        let uv = e.uv.xy + e.uv.zw * clamp(e.p / e.medio * 0.5 + 0.5, vec2f(0.002), vec2f(0.998));
        let raya = 1.0 - smoothstep(0.4, 1.4, abs(d + 0.8 * m.escala) / m.escala);
        return vec4f((mirar(muestras, uv) * 1.12 + raya * 0.14) * cubre, cubre);
    }
    if clase == BARRA {
        // Cristal ahumado: deja pasar el color de detrás, pero nunca tanto que no se lea lo de encima.
        let espeso = e.extra.y;
        let alto = e.p.y / e.medio.y * 0.5 + 0.5;
        let detras = mirar(velo, aqui / m.tam);
        let claro = dot(detras, vec3f(0.30, 0.55, 0.15));
        let tenue = mix(detras, detras / (1.0 + claro * 4.2), espeso);
        var col = tenue * mix(0.62, 0.40, alto * (1.0 - espeso * 0.5)) + mix(0.085, 0.015, smoothstep(0.0, mix(0.52, 0.16, espeso), alto)) * mix(1.0, 0.6, espeso);
        // Y se tiñe del color de la mesa.
        col = mix(col, e.tinte.rgb * mix(1.5, 0.75, alto), e.tinte.a);
        col += 0.10 * raton * (1.0 - espeso * 0.5);
        let raya = 1.0 - smoothstep(0.4, 1.4, abs(d + 0.8 * m.escala) / m.escala);
        col += raya * mix(0.34, 0.08, alto);
        return vec4f(col * cubre, cubre);
    }

    let uv = e.uv.xy + e.uv.zw * clamp(e.p / e.medio * 0.5 + 0.5, vec2f(0.0), vec2f(1.0));
    let dibujo = textureSampleLevel(cartas, suave, uv, 0.0);
    var col = vec3f(0.995, 0.985, 0.960) * (1.0 - dibujo.a) + dibujo.rgb;
    col *= mix(0.66, 1.02, sqrt(luz));

    // Barniz: una banda de luz en diagonal, que se mueve con el ratón, y el canto redondeado.
    let q = e.p / m.ancho;
    let banda = smoothstep(0.16, 0.0, abs(q.x * 0.80 + q.y * 0.60 + 0.36 - 0.30 * clamp(hacia.x / m.tam.x, -1.0, 1.0)) - 0.10);
    let gana = select(0.055, 0.13, clase == DORSO);
    col += (banda * gana + raton * gana) * (0.35 + 0.65 * luz);
    let t = clamp(1.0 + d / (m.ancho * 0.022), 0.0, 1.0);
    let lado = dot(n, normalize(vec2f(-0.45, -1.0)));
    col *= 1.0 + t * t * select(0.24, 0.10, lado > 0.0) * lado;
    let borde = 1.0 - smoothstep(0.0, 1.1 * m.escala, abs(d));
    col *= 1.0 - 0.30 * borde;
    let oro = vec3f(1.0, 0.78, 0.34);
    col = mix(col, oro, e.extra.y * (0.16 + 0.84 * smoothstep(-m.ancho * 0.045, 0.0, d)));
    return vec4f(col * cubre, cubre);
}
