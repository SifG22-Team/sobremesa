// Todo lo que va encima de la mesa. Cada pieza es un rectángulo; `clase` dice cómo se pinta.

struct Mundo { tam: vec2f, luz: vec2f, ancho: f32, avance: f32, escala: f32, _hueco: f32 }
@group(0) @binding(0) var<uniform> m: Mundo;
@group(0) @binding(1) var suave: sampler;
@group(0) @binding(2) var mesa: texture_2d<f32>;
@group(0) @binding(3) var velo: texture_2d<f32>;
@group(0) @binding(4) var cartas: texture_2d<f32>;
@group(0) @binding(5) var letras: texture_2d<f32>;
@group(0) @binding(6) var muestras: texture_2d<f32>;
@group(0) @binding(7) var tableros: texture_2d<f32>;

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
const VIDRIO = 11u;
const FICHA = 12u;
const SUELO = 13u;
const TABLERO = 14u;
const GRABADO = 17u;
const PAPEL = 18u;
const BLOQUE = 19u;
const HOYO = 20u;
const BOLA = 21u;

struct Pieza {
    @location(0) centro: vec2f,
    @location(1) medio: vec2f,
    @location(2) uv: vec4f,
    @location(3) tinte: vec4f,
    // clase, radio (o borrosidad), giro, vuelta
    @location(4) forma: vec4f,
    // opacidad y realce; en BARRA es lo oscuro que es el cristal, en LISO el grosor si solo se pinta el borde y en
    // MUESTRA lo que se apaga por abajo, para escribir encima. En FICHA, además, hacia dónde cae el canto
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
    if clase == CARA || clase == DORSO || clase == HUECO || clase == BARRA || clase == MUESTRA || clase == LISO || clase == VIDRIO || clase == SUELO || clase >= PAPEL { margen = 1.5; }
    if clase == FICHA { margen = 1.5 + max(abs(z.extra.z), abs(z.extra.w)); }
    let p = esquina * (z.medio + margen);
    let q = p * vec2f(z.forma.w, 1.0);
    let s = sin(z.forma.z);
    let k = cos(z.forma.z);
    let en = z.centro + vec2f(q.x * k - q.y * s, q.x * s + q.y * k);
    let pos = vec4f(en / m.tam * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
    return Sale(pos, p, z.medio, z.uv, z.tinte, z.forma, z.extra);
}

// Con `pow` y un número negativo, cada gráfica hace lo que quiere.
fn cuad(x: f32) -> f32 { return x * x; }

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

fn azar(p: vec2i) -> f32 {
    var h = u32(p.x) * 0x9E3779B1u ^ u32(p.y) * 0x85EBCA77u;
    h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
    h = (h ^ (h >> 12u)) * 0x297A2D39u;
    return f32(h ^ (h >> 15u)) / 4294967295.0;
}

fn ruido(p: vec2f) -> f32 {
    let i = vec2i(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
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
    if clase == TABLERO {
        // Ya viene pintado, y con lo transparente multiplicado.
        return textureSampleLevel(tableros, suave, aqui / m.tam, 0.0) * cubre;
    }
    if clase == LISO {
        var a = cubre * e.tinte.a;
        if e.extra.y > 0.0 { a *= clamp(0.5 + d + e.extra.y, 0.0, 1.0); }
        return vec4f(e.tinte.rgb * a, a);
    }
    if clase == MUESTRA {
        // Entre una mesa y la de al lado de la lámina no se mezcla nada. En pequeño se promedian varios puntos.
        let t = e.p / e.medio * 0.5 + 0.5;
        let paso = 0.25 / e.medio;
        var col = vec3f(0.0);
        for (var i = 0; i < 4; i++) {
            let en = t + paso * (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5);
            col += mirar(muestras, e.uv.xy + e.uv.zw * clamp(en, vec2f(0.002), vec2f(0.998))) * 0.25;
        }
        col *= 1.0 - e.extra.y * smoothstep(0.42, 0.92, t.y);
        let raya = 1.0 - smoothstep(0.4, 1.4, abs(d + 0.8 * m.escala) / m.escala);
        return vec4f((col * 1.12 + raya * 0.14) * cubre, cubre);
    }
    if clase == VIDRIO {
        // Una baldosa de vidrio: clara por arriba, con el reflejo curvo de una ventana y la luz que se junta abajo.
        let t = e.p / e.medio;
        let alto = t.y * 0.5 + 0.5;
        let tono = e.tinte.rgb;
        var col = mix(tono * 1.02 + 0.07, tono * 0.34, smoothstep(0.0, 0.95, alto));
        col += smoothstep(0.05, -0.05, t.y + 0.10 - 0.22 * t.x * t.x + 0.10 * t.x) * mix(0.24, 0.07, alto * 1.8);
        let charco = t - vec2f(0.25, 1.0);
        col += (tono * 0.75 + 0.05) * exp(-dot(charco, charco) * 2.1) * 0.62;
        // El canto biselado: coge luz por arriba y a la izquierda.
        let canto = clamp(1.0 + d / (min(e.medio.x, e.medio.y) * 0.17), 0.0, 1.0);
        let lado = dot(n, normalize(vec2f(-0.45, -1.0)));
        col += canto * canto * (max(lado, 0.0) * 0.46 - max(-lado, 0.0) * 0.20);
        col *= mix(0.50, 1.10, sqrt(luz));
        col += tono * raton * 0.34 + raton * 0.035;
        // Encendida, del color de `tinte` hacia el oro.
        col = mix(col, col * 0.72 + vec3f(1.0, 0.80, 0.42) * (0.42 + 0.30 * canto), e.extra.y);
        return vec4f(col * cubre, cubre);
    }
    if clase == SUELO {
        // Clara y un poco hundida: la sombra de las de alrededor le cae por arriba y por la izquierda.
        let alto = e.p.y / e.medio.y * 0.5 + 0.5;
        var col = mix(vec3f(0.800, 0.855, 0.920), vec3f(0.905, 0.940, 0.975), alto);
        col = mix(col, e.tinte.rgb, 0.10 + 0.55 * e.tinte.a);
        let canto = clamp(1.0 + d / (min(e.medio.x, e.medio.y) * 0.30), 0.0, 1.0);
        let lado = dot(n, normalize(vec2f(-0.55, -1.0)));
        col *= 1.0 - canto * canto * (max(lado, 0.0) * 0.30 - max(-lado, 0.0) * 0.05);
        col *= mix(0.66, 1.02, sqrt(luz));
        col = mix(col, vec3f(1.0, 0.84, 0.46), e.extra.y * 0.70);
        return vec4f(col * cubre, cubre);
    }
    if clase == FICHA {
        // `uv` es el color de la cara y si es oscura; `tinte`, el de la mitad de abajo del canto.
        let hondo = e.extra.zw;
        var donde = 0.0;
        var fuera = d;
        if d > -1.0 {
            // El canto es la cara arrastrada: se busca el primer sitio del recorrido que tapa este punto.
            var a = 0.0;
            var b = 1.0;
            for (var i = 0; i < 7; i++) {
                let x = mix(a, b, 0.36);
                let y = mix(a, b, 0.64);
                if distancia(e.p - hondo * x, e.medio, r) < distancia(e.p - hondo * y, e.medio, r) { b = y; } else { a = x; }
            }
            donde = (a + b) * 0.5;
            fuera = min(d, distancia(e.p - hondo * donde, e.medio, r));
            a = 0.0;
            b = donde;
            for (var i = 0; i < 6; i++) {
                let x = (a + b) * 0.5;
                if distancia(e.p - hondo * x, e.medio, r) > 0.0 { a = x; } else { b = x; }
            }
            donde = b;
        }
        let silueta = clamp(0.5 - fuera, 0.0, 1.0) * opaca;
        let cara = clamp(0.5 - d, 0.0, 1.0);
        let claro = mix(0.86, 1.03, sqrt(luz));
        let oscura = e.uv.w;
        // A la derecha le da algo más de luz que por abajo.
        let lado_canto = normal(e.p - hondo * donde, e.medio, r);
        let lateral = mix(0.60, 0.86, smoothstep(0.1, 0.9, lado_canto.x));
        var canto = mix(e.uv.rgb * vec3f(0.97, 0.90, 0.76) + 0.10 * oscura, e.tinte.rgb, smoothstep(0.43, 0.49, donde)) * lateral;
        canto *= 1.0 - 0.40 * exp(-cuad((donde - 0.46) / 0.045));
        canto += (0.16 * exp(-cuad((donde - 0.10) / 0.10)) + 0.10 * exp(-cuad((donde - 0.60) / 0.08))) * lateral;
        canto *= 1.0 - 0.42 * smoothstep(0.72, 1.0, donde);

        let t = e.p / e.medio;
        var col = e.uv.rgb * mix(vec3f(1.0), vec3f(0.945, 0.895, 0.815), smoothstep(-0.7, 1.2, t.y * 0.80 + t.x * 0.35) * (1.0 - oscura));
        // Aguas del hueso, apenas.
        col *= 1.0 + 0.030 * sin(t.x * 2.3 + t.y * 3.1 + sin(t.y * 4.0 + aqui.x * 0.006) * 1.4) * (1.0 - oscura);
        // El filo redondeado: coge luz arriba y a la izquierda, y se oscurece al caer por abajo y a la derecha.
        let filo = clamp(1.0 + d / (min(e.medio.x, e.medio.y) * 0.15), 0.0, 1.0);
        let lado = dot(n, normalize(vec2f(-0.55, -1.0)));
        col += filo * filo * max(lado, 0.0) * mix(0.16, 0.34, oscura);
        col *= 1.0 - filo * filo * max(-lado, 0.0) * 0.26;
        // Un reflejo ancho y suave, que se mueve con el ratón.
        let q = t * 0.5 + 0.5;
        let barniz = smoothstep(0.34, 0.0, abs(q.x * 0.55 + q.y - 0.36 - 0.35 * clamp(hacia.x / m.tam.x, -1.0, 1.0)));
        col += barniz * mix(0.022, 0.085, oscura) + raton * 0.035;
        // Elegida: se baña de una luz azul, más fuerte por el filo.
        let azul = mix(vec3f(0.47, 0.74, 1.0), vec3f(0.20, 0.46, 0.92), oscura);
        col = mix(col, azul, e.extra.y * (0.44 + 0.50 * smoothstep(-min(e.medio.x, e.medio.y) * 0.26, 0.0, d)));
        canto = mix(canto, vec3f(0.50, 0.74, 1.0) * lateral, e.extra.y * 0.55);
        col = mix(canto, col, cara) * claro;
        return vec4f(col * silueta, silueta);
    }
    if clase == GRABADO {
        // Un dibujo tallado y pintado: sombra por dentro del borde de arriba y un filo de luz por fuera del de abajo.
        let de = e.uv.xy;
        let a = e.uv.xy + e.uv.zw;
        let uv = de + e.uv.zw * (e.p / e.medio * 0.5 + 0.5);
        let paso = e.uv.zw / (2.0 * e.medio) * clamp(e.medio.y * 0.022, 0.6, 2.2) * vec2f(0.7, 1.0);
        let c = textureSampleLevel(letras, suave, uv, 0.0);
        let antes = textureSampleLevel(letras, suave, clamp(uv - paso, de, a), 0.0).a;
        let dentro = max(c.a - antes, 0.0);
        let filo = max(antes - c.a, 0.0) * mix(0.60, 0.12, e.tinte.b);
        let claro = mix(0.88, 1.03, sqrt(luz));
        let col = c.rgb * (1.0 - 0.50 * dentro) * claro + vec3f(filo) * (1.0 - c.a);
        return vec4f(col, c.a + filo * (1.0 - c.a)) * opaca;
    }
    if clase == PAPEL {
        // El suelo del Tintero: un pliego claro con la cuadrícula apenas marcada. `extra.z` es lo que mide una casilla.
        let lado = e.extra.z;
        let q = (e.p + e.medio) / lado;
        let f = abs(fract(q) - 0.5) * lado;
        let junta = lado * 0.5 - max(f.x, f.y);
        var col = e.tinte.rgb * (1.02 - 0.06 * (e.p.y / e.medio.y * 0.6 + e.p.x / e.medio.x * 0.4));
        col *= 0.985 + 0.03 * ruido(aqui / m.escala * 0.9);
        let linea = clamp(1.3 - junta / m.escala, 0.0, 1.0);
        col *= 1.0 - 0.060 * linea;
        col += 0.035 * clamp(1.0 - abs(junta - 1.6 * m.escala) / m.escala, 0.0, 1.0);
        let a = clamp(0.5 - d, 0.0, 1.0) * opaca;
        return vec4f(col * mix(0.90, 1.03, sqrt(luz)) * a, a);
    }
    if clase == BLOQUE {
        // Un bloque de porcelana. `uv.x` dice de qué tipo es y `uv.y`, una semilla; `extra.y`, si está o no está.
        let tipo = u32(e.uv.x + 0.5);
        let q = e.p / e.medio;
        let base = e.tinte.rgb;
        let lado = dot(n, normalize(vec2f(-0.55, -1.0)));
        let p = q * 1.7 + e.uv.y * vec2f(7.3, 3.9);
        var dd = d;
        if tipo == 1u { dd += (capas(p * 1.7, 3) - 0.34) * e.medio.x * 0.34 * smoothstep(-0.34 * e.medio.x, 0.0, d); }
        let a = clamp(0.5 - dd, 0.0, 1.0) * opaca;
        if tipo >= 6u {
            // Marcas en el suelo: por dónde se pasa, o dónde se corre más o menos.
            var marca = 0.0;
            var col = base;
            if tipo == 6u {
                let x = fract((q.x - abs(q.y) * -0.55) * 1.0 + 0.5);
                marca = smoothstep(0.10, 0.16, x) * smoothstep(0.52, 0.46, x) * smoothstep(0.90, 0.80, abs(q.y));
                return vec4f(mix(col * 0.50 + 0.42, col, marca) * a, a) * (0.62 + 0.38 * marca);
            }
            // Una cuesta: las marcas corren hacia donde empuja.
            let x = fract(q.x + abs(q.y) * 0.62 - e.extra.y);
            let px = 1.5 / e.medio.x;
            marca = smoothstep(0.08, 0.08 + px, x) * smoothstep(0.44, 0.44 - px, x) * smoothstep(0.86, 0.86 - px, abs(q.y));
            let fuerza = clamp(0.5 - max(d, abs(q.y) * e.medio.y - e.medio.y), 0.0, 1.0) * opaca * (0.20 + 0.52 * marca);
            return vec4f(col * fuerza, fuerza);
        }
        let ancho = min(e.medio.x, e.medio.y) * 0.24;
        let bisel = smoothstep(-ancho, -ancho + 1.5 * m.escala, dd);
        let filo = clamp(1.0 + dd / ancho, 0.0, 1.0);
        var col = base * (1.03 - 0.07 * (q.y * 0.7 + q.x * 0.4));
        var cubre = 1.0;
        if tipo == 2u {
            // Pintura fresca chorreando por delante.
            let chorro = 0.16 + 0.24 * sin(q.x * 4.4 + e.uv.y * 20.0) + 0.10 * sin(q.x * 7.9 + e.uv.y * 9.0);
            let moja = smoothstep(chorro + 0.05, chorro - 0.05, q.y);
            let labio = exp(-cuad((q.y - chorro + 0.10) / 0.09));
            col = mix(vec3f(0.86, 0.85, 0.91), col * 1.05 + labio * 0.26, moja);
            col *= 1.0 - 0.28 * exp(-cuad((q.y - chorro - 0.07) / 0.08)) * (1.0 - moja);
        }
        if tipo == 3u {
            // Un vidrio de color.
            cubre = 0.60 + 0.26 * filo * filo + 0.20 * smoothstep(0.06, 0.0, abs(q.x + q.y + 0.5));
            col += 0.34 * smoothstep(0.10, 0.0, abs(q.x + q.y + 0.5)) + 0.20 * filo * filo;
        }
        col *= 1.0 + bisel * lado * select(0.24, 0.16, tipo == 3u);
        col += bisel * max(lado, 0.0) * 0.10;
        col *= 1.0 - 0.20 * smoothstep(-1.4 * m.escala, 0.0, dd);
        if tipo == 1u {
            // Dos grietas que cruzan el bloque, quebradas, con su filo de luz.
            let quiebra = vec2f(ruido(p.yx * 2.2 + 5.0), ruido(p * 2.2 + 11.0)) - 0.5;
            let cruza = q + quiebra * 0.95;
            let uno = cruza.x * 0.55 + cruza.y - 0.12;
            let otro = select(cruza.y * 0.35 - cruza.x + 0.10, 9.0, uno > 0.0 && e.uv.y > 0.5 || uno < 0.0 && e.uv.y <= 0.5);
            let px = 1.0 / e.medio.x;
            let g = min(abs(uno), abs(otro));
            let corte = smoothstep(0.050 + px, 0.018, g);
            col *= 1.0 - 0.60 * corte;
            col += 0.26 * smoothstep(0.050 + px, 0.018, min(abs(uno - 0.075), abs(otro - 0.075))) * (1.0 - corte);
        }
        if tipo == 4u {
            // El ojo de una cerradura.
            let ojo = min(length(q - vec2f(0.0, -0.14)) - 0.20, max(abs(q.x) - 0.075 - 0.10 * (q.y + 0.1), abs(q.y - 0.16) - 0.26));
            let px = 1.0 / e.medio.x;
            col = mix(col, vec3f(1.0), 0.45 * smoothstep(0.07 + px, 0.07, ojo - 0.0));
            col = mix(col, base * 0.16, smoothstep(px, -px, ojo));
        }
        if tipo == 5u {
            // De reloj: cuando no está, solo queda su sombra en el suelo.
            let esta = e.extra.y;
            let r = length(q);
            let px = 1.5 / e.medio.x;
            let aro = smoothstep(px * 1.6, 0.0, abs(r - 0.46) - 0.02);
            let aguja = min(max(abs(q.x) - 0.04, abs(q.y + 0.13) - 0.15), max(abs(q.y) - 0.04, abs(q.x - 0.10) - 0.12));
            col = mix(col, base * 0.34, max(aro, smoothstep(px, 0.0, aguja)));
            let borde = smoothstep(-2.6 * m.escala, -1.4 * m.escala, dd);
            cubre = mix(0.10 + 0.42 * borde + 0.16 * aro, 1.0, esta);
        }
        col = mix(col, vec3f(1.0), e.uv.z);
        return vec4f(col * mix(0.88, 1.03, sqrt(luz)) * a * cubre, a * cubre);
    }
    if clase == HOYO {
        // Un anillo de color con un embudo en medio.
        let q = e.p / e.medio;
        let r = length(q);
        let base = e.tinte.rgb;
        let px = 1.0 / e.medio.x;
        let fuera = (r - 0.96) * e.medio.x;
        let lado = dot(q / max(r, 0.001), normalize(vec2f(-0.55, -1.0)));
        let bisel = smoothstep(-e.medio.x * 0.09, -e.medio.x * 0.09 + 1.5 * m.escala, fuera);
        var col = base * (1.04 - 0.10 * (q.y * 0.7 + q.x * 0.4));
        col *= 1.0 + bisel * lado * 0.26;
        // Un ribete claro que sigue la boca.
        col = mix(col, mix(base, vec3f(1.0), 0.45), smoothstep(0.030, 0.012, abs(r - 0.78)) * 0.8);
        let hacia_dentro = -q / max(r, 0.001);
        let pared = dot(hacia_dentro, normalize(vec2f(-0.55, -1.0)));
        let hondo = clamp((0.70 - r) / 0.34, 0.0, 1.0);
        let embudo = base * (0.74 + 0.40 * pared) * (1.0 - 0.52 * hondo);
        col = mix(col, embudo, smoothstep(0.70 + px, 0.70 - px, r));
        let negro = mix(vec3f(0.015, 0.015, 0.03), base * 0.30, smoothstep(-0.1, 0.5, q.y + 0.2 * q.x));
        col = mix(col, negro, smoothstep(0.37 + px, 0.37 - px, r));
        col += base * smoothstep(0.050, 0.0, abs(r - 0.385)) * 0.45 * max(-pared, 0.0);
        // Cuando una bola de su color anda cerca, se enciende.
        col += (base * 0.55 + 0.12) * e.extra.y * smoothstep(0.34, 0.80, r);
        col *= 1.0 - 0.22 * smoothstep(-1.4 * m.escala, 0.0, fuera);
        let a = clamp(0.5 - fuera, 0.0, 1.0) * opaca;
        return vec4f(col * mix(0.90, 1.03, sqrt(luz)) * a, a);
    }
    if clase == BOLA {
        // Una canica de vidrio que rueda de verdad: `uv` es cómo está girada.
        let q = e.p / e.medio;
        let r = length(q);
        let a = clamp((1.0 - r) * e.medio.x + 0.5, 0.0, 1.0) * opaca;
        let z = sqrt(max(1.0 - r * r, 0.0));
        let N = vec3f(q, z);
        let P = N - 2.0 * cross(e.uv.xyz, e.uv.w * N - cross(e.uv.xyz, N));
        let base = e.tinte.rgb;
        let L = normalize(vec3f(-0.48, -0.70, 0.62));
        let difusa = max(dot(N, L), 0.0);
        // Dentro lleva una cinta blanca retorcida.
        let cinta = abs(P.y + 0.34 * sin(P.x * 3.0 + 1.0) + 0.10);
        let veta = smoothstep(0.20, 0.10, cinta) * (0.35 + 0.65 * smoothstep(-0.5, 0.6, P.z));
        var col = base * (0.34 + 0.66 * difusa);
        col = mix(col, mix(base, vec3f(1.0), 0.70) * (0.52 + 0.55 * difusa), veta * 0.62);
        // La luz que la atraviesa sale por el lado de la sombra.
        col += base * pow(max(dot(normalize(q + vec2f(0.0001)), normalize(vec2f(0.48, 0.70))), 0.0), 2.0) * smoothstep(0.35, 0.95, r) * 0.75;
        col *= 1.0 - 0.34 * smoothstep(0.86, 1.0, r);
        let H = normalize(L + vec3f(0.0, 0.0, 1.0));
        col += pow(max(dot(N, H), 0.0), 90.0) * 1.1 + pow(max(dot(N, H), 0.0), 12.0) * 0.16;
        col += 0.20 * smoothstep(0.30, 0.0, length((q - vec2f(-0.28, -0.56)) * vec2f(1.0, 2.1)));
        return vec4f(col * (1.0 - e.extra.y) * a, a);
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
