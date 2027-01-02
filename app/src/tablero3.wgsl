// Los tableros en tres dimensiones: piezas torneadas, su sombra y su reflejo en el tablero.

struct Mundo {
    vista: mat4x4f,
    luz: mat4x4f,
    // Dónde está el ojo, y en w qué tablero es: 0 de cuadros, 1 de backgammon, 2 ninguno
    ojo: vec4f,
    // Hacia dónde está la luz, y en w de qué está hecho: 0 madera, 1 mármol, 2 metal
    foco: vec4f,
    // Medio ancho y medio fondo de la parte que se juega; cuántos pies hay; y la escala de la pantalla
    medida: vec4f,
    casillas: array<vec4f, 64>,
    // Dónde se apoya cada cosa: x, z, radio y lo que oscurece
    pies: array<vec4f, 40>,
}
@group(0) @binding(0) var<uniform> m: Mundo;
@group(0) @binding(1) var sombras: texture_depth_2d;
@group(0) @binding(2) var compara: sampler_comparison;

const PIEZA = 0u;
const TAPA = 1u;
const MARCO = 2u;
const SUELO = 3u;
const DADO = 4u;

struct Entra {
    @location(0) en: vec3f,
    @location(1) normal: vec3f,
    // Por columnas: los ejes y el sitio. En w, la clase, el lado, la semilla y lo opaca que es
    @location(2) a: vec4f,
    @location(3) b: vec4f,
    @location(4) c: vec4f,
    @location(5) d: vec4f,
    @location(6) brillo: vec4f,
}

struct Sale {
    @builtin(position) pos: vec4f,
    @location(0) en: vec3f,
    @location(1) normal: vec3f,
    // Como si no se hubiera movido del torno
    @location(2) suya: vec3f,
    @location(3) normal_suya: vec3f,
    @location(4) @interpolate(flat) clase: vec4f,
    @location(5) @interpolate(flat) brillo: vec4f,
}

fn sale(e: Entra) -> Sale {
    let giro = mat3x3f(e.a.xyz, e.b.xyz, e.c.xyz);
    var s: Sale;
    s.en = giro * e.en + e.d.xyz;
    s.normal = giro * e.normal;
    s.suya = e.en;
    s.normal_suya = e.normal;
    s.clase = vec4f(e.a.w, e.b.w, e.c.w, e.d.w);
    s.brillo = e.brillo;
    s.pos = m.vista * vec4f(s.en, 1.0);
    return s;
}

@vertex fn vertice(e: Entra) -> Sale { return sale(e); }

// Lo mismo, del otro lado del tablero: lo que se ve reflejado en él.
@vertex fn espejo(e: Entra) -> Sale {
    var s = sale(e);
    s.pos = m.vista * vec4f(s.en.x, -s.en.y, s.en.z, 1.0);
    return s;
}

@vertex fn sombra(e: Entra) -> @builtin(position) vec4f {
    let giro = mat3x3f(e.a.xyz, e.b.xyz, e.c.xyz);
    return m.luz * vec4f(giro * e.en + e.d.xyz, 1.0);
}

// Ruido.

fn azar(p: vec3f) -> f32 {
    var q = fract(p * vec3f(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn ruido(p: vec3f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(azar(i), azar(i + vec3f(1, 0, 0)), u.x), mix(azar(i + vec3f(0, 1, 0)), azar(i + vec3f(1, 1, 0)), u.x), u.y);
    let b = mix(mix(azar(i + vec3f(0, 0, 1)), azar(i + vec3f(1, 0, 1)), u.x), mix(azar(i + vec3f(0, 1, 1)), azar(i + vec3f(1, 1, 1)), u.x), u.y);
    return mix(a, b, u.z);
}

fn nube(p: vec3f) -> f32 {
    var q = p;
    var s = 0.0;
    var k = 0.5;
    for (var i = 0; i < 4; i++) {
        s += ruido(q) * k;
        q = q * 2.03 + vec3f(17.1, 3.7, 9.2);
        k *= 0.5;
    }
    return s / 0.9375;
}

// De qué está hecho un punto.

struct Hecho { color: vec3f, aspero: f32, metal: f32, barniz: f32 }

// Madera: anillos alrededor de un eje que no pasa por el centro, y poros a lo largo.
fn madera(p: vec3f, clara: vec3f, oscura: vec3f) -> vec3f {
    let torcida = p + vec3f(nube(p * 1.3) * 0.35, 0.0, nube(p * 1.3 + 9.0) * 0.35);
    let r = length(torcida.xz * vec2f(1.0, 0.55) + vec2f(0.9, 0.35)) * 9.0;
    let anillo = fract(r + ruido(p * 3.0) * 0.25);
    let veta = smoothstep(0.0, 0.75, anillo) * (1.0 - smoothstep(0.86, 1.0, anillo));
    let poros = ruido(p * vec3f(70.0, 5.0, 70.0));
    let manchas = nube(p * vec3f(2.0, 0.6, 2.0));
    var c = mix(clara, oscura, veta * 0.55 + (manchas - 0.5) * 0.5);
    c *= 0.90 + 0.16 * poros;
    return max(c, vec3f(0.0));
}

// Mármol: vetas finas donde el ruido cambia de signo.
fn marmol(p: vec3f, fondo: vec3f, veta: vec3f, fuerza: f32) -> vec3f {
    let q = p * 1.5;
    let onda = vec3f(nube(q), nube(q + 5.2), nube(q + 11.3));
    let n = nube(q * 1.3 + onda * 2.6);
    let fina = 1.0 - smoothstep(0.0, 0.055, abs(n - 0.5));
    let ancha = 1.0 - smoothstep(0.0, 0.22, abs(nube(q * 0.7 + onda * 1.4 + 3.0) - 0.52));
    return mix(fondo, veta, clamp(fina * 0.75 + ancha * 0.30, 0.0, 1.0) * fuerza) * (0.93 + 0.14 * n);
}

fn de_que_es(p: vec3f, lado: f32, semilla: f32) -> Hecho {
    let q = p + vec3f(semilla * 7.3, semilla * 1.9, semilla * 4.1);
    let material = u32(m.foco.w);
    if material == 1u {
        let claro = marmol(q, vec3f(0.80, 0.77, 0.71), vec3f(0.33, 0.30, 0.28), 0.85);
        let oscuro = marmol(q, vec3f(0.018, 0.022, 0.026), vec3f(0.36, 0.33, 0.27), 0.55);
        return Hecho(mix(claro, oscuro, lado), 0.14, 0.0, 1.0);
    }
    if material == 2u {
        let roce = ruido(p * vec3f(6.0, 160.0, 6.0)) * 0.05;
        let claro = vec3f(0.76, 0.75, 0.73);
        let oscuro = vec3f(0.42, 0.21, 0.10);
        return Hecho(mix(claro, oscuro, lado) * (0.96 + roce), 0.20 + roce, 1.0, 0.0);
    }
    let claro = madera(q, vec3f(0.74, 0.47, 0.21), vec3f(0.50, 0.26, 0.09));
    let oscuro = madera(q, vec3f(0.105, 0.030, 0.014), vec3f(0.030, 0.009, 0.006));
    return Hecho(mix(claro, oscuro, lado), 0.30, 0.0, 0.85);
}

// La luz: una habitación a oscuras con una lámpara grande arriba, otra a la izquierda y un filo detrás.

fn lampara(d: vec3f, hacia: vec3f, medio: vec2f, borde: f32) -> f32 {
    let k = dot(d, hacia);
    if k <= 0.02 { return 0.0; }
    let lado = normalize(cross(vec3f(0.0, 1.0, 0.02), hacia));
    let alto = cross(hacia, lado);
    let q = abs(vec2f(dot(d, lado), dot(d, alto)) / k);
    let f = 1.0 - smoothstep(medio - borde, medio + borde, q);
    return f.x * f.y;
}

fn cuarto(d: vec3f, aspero: f32) -> vec3f {
    let b = 0.05 + aspero * 0.9;
    let apaga = 1.0 / (1.0 + aspero * 1.6);
    var c = mix(vec3f(0.022, 0.020, 0.020), vec3f(0.085, 0.095, 0.120), smoothstep(-0.3, 1.0, d.y));
    c += vec3f(1.00, 0.95, 0.86) * 3.4 * apaga * lampara(d, normalize(vec3f(-0.30, 1.0, -0.62)), vec2f(0.62, 0.30), b);
    c += vec3f(0.62, 0.74, 1.00) * 1.5 * apaga * lampara(d, normalize(vec3f(-1.0, 0.45, 0.35)), vec2f(0.20, 0.75), b);
    c += vec3f(1.00, 0.78, 0.52) * 1.1 * apaga * lampara(d, normalize(vec3f(1.0, 0.30, -0.45)), vec2f(0.16, 0.65), b);
    return c;
}

fn iluminado(en: vec3f, normal: vec3f) -> f32 {
    let q = m.luz * vec4f(en + normal * 0.025, 1.0);
    let uv = q.xy * vec2f(0.5, -0.5) + 0.5;
    // Donde la lámpara no llega a mirar no hay nada que dé sombra.
    if any(uv < vec2f(0.0)) || any(uv > vec2f(1.0)) || q.z <= 0.0 || q.z >= 1.0 { return 1.0; }
    // Un girasol de muestras, vuelto de otra manera en cada punto para que el borde no haga escalones.
    let suerte = azar(floor(en * 700.0)) * 6.2832;
    var s = 0.0;
    for (var i = 0; i < 16; i++) {
        let g = f32(i) * 2.39996 + suerte;
        let r = sqrt((f32(i) + 0.5) / 16.0) * 0.0046;
        s += textureSampleCompareLevel(sombras, compara, uv + vec2f(cos(g), sin(g)) * r, q.z - 0.0012);
    }
    return s / 16.0;
}

fn fresnel(f0: vec3f, k: f32) -> vec3f {
    return f0 + (1.0 - f0) * pow(clamp(1.0 - k, 0.0, 1.0), 5.0);
}

fn alumbra(h: Hecho, en: vec3f, n: vec3f, ojo: vec3f, tapado: f32) -> vec3f {
    let v = normalize(ojo - en);
    let l = m.foco.xyz;
    let nv = max(dot(n, v), 0.0);
    let nl = max(dot(n, l), 0.0);
    let luz = iluminado(en, n) * nl;
    // El ambiente viene sobre todo de arriba, y un poco del propio tablero.
    let arriba = n.y * 0.5 + 0.5;
    let ambiente = mix(vec3f(0.115, 0.090, 0.070), vec3f(0.235, 0.250, 0.290), arriba) * tapado;
    let lateral = vec3f(0.20, 0.24, 0.32) * max(dot(n, normalize(vec3f(-0.8, 0.35, 0.75))), 0.0) * tapado;
    var c = h.color * (1.0 - h.metal) * (vec3f(1.00, 0.94, 0.84) * 1.20 * luz + ambiente + lateral);
    let r = reflect(-v, n);
    let f0 = mix(vec3f(0.045 * h.barniz), h.color, h.metal);
    let f = fresnel(f0, nv) * mix(h.barniz, 1.0, h.metal);
    // Lo que se refleja mirando hacia abajo es el tablero, no la habitación.
    let suelo = smoothstep(-0.25, 0.10, r.y);
    var env = cuarto(r, h.aspero) * mix(0.22, 1.0, suelo) * mix(0.35, 1.0, tapado);
    // El metal no tiene más color que lo que refleja: que vea una habitación menos oscura.
    let claro = mix(vec3f(0.26, 0.235, 0.21), mix(vec3f(0.20, 0.21, 0.23), vec3f(0.50, 0.52, 0.56), smoothstep(0.0, 0.9, r.y)), suelo);
    env += claro * h.metal * mix(0.45, 1.0, tapado);
    c += f * env * mix(1.0, 0.75 + 0.25 * luz, h.metal);
    // El destello de la lámpara.
    let medio = normalize(l + v);
    let a = max(h.aspero * h.aspero, 0.012);
    let nh = max(dot(n, medio), 0.0);
    let t = nh * nh * (a * a - 1.0) + 1.0;
    c += f * min(a * a / (3.14159 * t * t), 24.0) * 0.16 * luz;
    return c;
}

fn a_pantalla(c: vec3f) -> vec3f {
    let x = max(c, vec3f(0.0)) * 1.12;
    let t = (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14);
    return pow(clamp(t, vec3f(0.0), vec3f(1.0)), vec3f(1.0 / 2.2));
}

// Lo que tapan la luz las piezas que están cerca, aunque no le den sombra.
fn al_pie(en: vec2f) -> f32 {
    var s = 1.0;
    for (var i = 0; i < i32(m.medida.z); i++) {
        let p = m.pies[i];
        let d = length(en - p.xy) / p.z;
        s *= 1.0 - p.w * exp(-d * d * 1.15);
    }
    return s;
}

// Una raya de ese ancho. `a` es lo que mide ahí un punto de la pantalla.
fn banda(x: f32, ancho: f32, a: f32) -> f32 {
    return 1.0 - smoothstep(ancho - a, ancho + a, abs(x));
}

// Los colores que llegan de fuera vienen como se ven en la pantalla.
fn encendido(luz: vec3f) -> vec3f { return pow(luz, vec3f(2.2)) * 0.85; }

// La cara del tablero de cuadros.
fn cuadros(en: vec3f) -> Hecho {
    let p = en.xz + 4.0;
    let c = clamp(floor(p), vec2f(0.0), vec2f(7.0));
    // a1 abajo a la izquierda, y es oscura.
    let col = c.x;
    let fila = 7.0 - c.y;
    let oscura = 1.0 - ((col + fila) % 2.0);
    let n = col + fila * 8.0;
    // Cada casilla es de otro trozo, y las vetas van cruzadas.
    var q = vec3f(en.x, 0.0, en.z) + vec3f(n * 3.17, n * 1.31, n * 2.23);
    if oscura > 0.5 { q = q.zyx; }
    var h: Hecho;
    let material = u32(m.foco.w);
    if material == 1u {
        h = Hecho(mix(marmol(q, vec3f(0.36, 0.335, 0.29), vec3f(0.17, 0.15, 0.13), 0.8),
                      marmol(q, vec3f(0.012, 0.034, 0.027), vec3f(0.10, 0.155, 0.125), 0.6), oscura), 0.06, 0.0, 1.0);
    } else if material == 2u {
        h = Hecho(mix(vec3f(0.150, 0.160, 0.175), vec3f(0.010, 0.0115, 0.0145), oscura) * (0.94 + 0.12 * ruido(en * vec3f(90.0, 1.0, 3.0))), 0.07, 0.0, 1.0);
    } else {
        h = Hecho(mix(madera(q.yxz * vec3f(1.0, 0.35, 1.0), vec3f(0.400, 0.225, 0.092), vec3f(0.270, 0.132, 0.045)),
                      madera(q.yxz * vec3f(1.0, 0.35, 1.0), vec3f(0.082, 0.027, 0.012), vec3f(0.034, 0.011, 0.006)), oscura), 0.10, 0.0, 0.9);
    }
    // La junta entre casillas, y un filete alrededor.
    let j = p - round(p);
    let fino = max(fwidth(p), vec2f(1e-4));
    let junta = max(banda(j.x, 0.010, fino.x), banda(j.y, 0.010, fino.y));
    h.color = mix(h.color, h.color * 0.35, junta);
    let luz = m.casillas[u32(n)];
    let dentro = abs(p - c - 0.5);
    let borde = max(dentro.x, dentro.y);
    let aro = smoothstep(0.34, 0.49, borde) * 0.75 + 0.28;
    h.color = mix(h.color, encendido(luz.rgb), luz.a * aro);
    return h;
}

// La cara del backgammon: veinticuatro puntas, la barra y las bandejas.
fn puntas(en: vec3f) -> Hecho {
    let material = u32(m.foco.w);
    var h: Hecho;
    let pano = ruido(en * 60.0) * 0.5 + ruido(en * 130.0) * 0.5;
    var fondo = vec3f(0.016, 0.052, 0.040);
    var clara = vec3f(0.56, 0.42, 0.24);
    var oscura = vec3f(0.155, 0.028, 0.022);
    if material == 1u { fondo = vec3f(0.090, 0.088, 0.085); clara = vec3f(0.62, 0.58, 0.50); oscura = vec3f(0.020, 0.058, 0.048); }
    if material == 2u { fondo = vec3f(0.020, 0.023, 0.030); clara = vec3f(0.36, 0.38, 0.41); oscura = vec3f(0.19, 0.095, 0.045); }
    h = Hecho(fondo * (0.72 + 0.56 * pano), 0.75, 0.0, 0.25);
    // Cada mitad lleva seis puntas de ancho 1: a la izquierda y a la derecha de la barra.
    // Lo que mide un punto de la pantalla, antes de partir el tablero en trozos: en los cortes saldría una raya.
    let a = max(0.5 * fwidth(en.x) + 0.1 * fwidth(en.z), 1e-4);
    var x = en.x + 7.3;
    var mitad = 0.0;
    if en.x > -0.1 { x = en.x - 0.0; mitad = 1.0; }
    let i = floor(x);
    if i >= 0.0 && i < 6.0 {
        let arriba = en.z < 0.0;
        let z = 5.4 - abs(en.z);
        let largo = 4.35;
        let f = abs(x - i - 0.5);
        let d = 0.44 * (1.0 - z / largo) - f;
        let punta = smoothstep(-a, a, d) * step(z, largo);
        let col = mitad * 6.0 + i;
        // Del 24 al 13 por arriba de izquierda a derecha visto al revés: 12 … 1 abajo, 13 … 24 arriba.
        let punto = select(12.0 - col, 13.0 + col, arriba);
        let par = punto % 2.0;
        let c = mix(clara, oscura, par);
        h.color = mix(h.color, c * (0.80 + 0.40 * pano), punta);
        let filo = (1.0 - smoothstep(0.012, 0.012 + 2.0 * a, abs(d - 0.022))) * step(z, largo);
        h.color = mix(h.color, vec3f(0.50, 0.37, 0.19), filo * 0.55);
        let luz = m.casillas[u32(punto)];
        h.color = mix(h.color, encendido(luz.rgb), luz.a * punta * 0.8);
    }
    // La bandeja de la derecha: la mitad de abajo es de quien juega.
    if en.x > 6.2 {
        let luz = m.casillas[select(0u, 25u, en.z < 0.0)];
        h.color = mix(h.color * 0.75, encendido(luz.rgb), luz.a * 0.7);
    }
    return h;
}

fn dado(p: vec3f, n: vec3f, lado: f32) -> Hecho {
    var h = Hecho(mix(vec3f(0.80, 0.76, 0.68), vec3f(0.12, 0.016, 0.014), lado), 0.16, 0.0, 1.0);
    let a = abs(n);
    var q = p.xy;
    var cara = select(6u, 1u, n.z > 0.0);
    if a.y > a.x && a.y > a.z { q = p.xz; cara = select(5u, 2u, n.y > 0.0); }
    else if a.x > a.z { q = p.zy; cara = select(4u, 3u, n.x > 0.0); }
    var d = 9.0;
    let k = 0.235;
    if cara % 2u == 1u { d = min(d, length(q)); }
    if cara > 1u { d = min(d, min(length(q - vec2f(k, k)), length(q + vec2f(k, k)))); }
    if cara > 3u { d = min(d, min(length(q - vec2f(k, -k)), length(q + vec2f(k, -k)))); }
    if cara == 6u { d = min(d, min(length(q - vec2f(k, 0.0)), length(q + vec2f(k, 0.0)))); }
    let borde = max(fwidth(d), 1e-4);
    h.color = mix(mix(vec3f(0.020, 0.018, 0.018), vec3f(0.85, 0.80, 0.70), lado), h.color, smoothstep(0.088 - borde, 0.088 + borde, d));
    return h;
}

// Color de una pieza en un punto. `ojo` cambia si es la del espejo.
fn de_la_pieza(e: Sale, ojo: vec3f) -> vec4f {
    let clase = u32(e.clase.x);
    var n = normalize(e.normal);
    var h: Hecho;
    var tapado = mix(0.42, 1.0, smoothstep(0.0, 0.55, e.en.y));
    if clase == DADO {
        h = dado(e.suya, normalize(e.normal_suya), e.clase.y);
        tapado = 0.8;
    } else if clase == MARCO {
        // El listón: las vetas van a lo largo de cada lado.
        var q = e.en;
        if abs(e.en.x) / (m.medida.x + 0.6) > abs(e.en.z) / (m.medida.y + 0.6) { q = q.zyx; }
        let p = q.yxz * vec3f(1.0, 0.22, 1.0) + vec3f(3.0);
        let material = u32(m.foco.w);
        if material == 1u { h = Hecho(marmol(e.en * 0.8, vec3f(0.020, 0.022, 0.025), vec3f(0.16, 0.145, 0.115), 0.5), 0.12, 0.0, 0.55); }
        else if material == 2u { h = Hecho(vec3f(0.060, 0.064, 0.072) * (0.9 + 0.2 * ruido(q * vec3f(3.0, 120.0, 120.0))), 0.28, 0.0, 0.7); }
        else { h = Hecho(madera(p, vec3f(0.185, 0.062, 0.024), vec3f(0.070, 0.021, 0.010)), 0.22, 0.0, 0.30); }
        tapado = mix(0.55, 1.0, smoothstep(-0.45, 0.0, e.en.y)) * mix(1.0, al_pie(e.en.xz), 0.6);
    } else {
        h = de_que_es(e.suya * 1.15, e.clase.y, e.clase.z);
    }
    var c = alumbra(h, e.en, n, ojo, tapado);
    // Encendida: más por los bordes, como si le diera la luz por detrás.
    let borde = pow(max(1.0 - max(dot(n, normalize(ojo - e.en)), 0.0), 0.0), 2.0);
    c += e.brillo.rgb * e.brillo.a * (0.10 + 0.95 * borde);
    return vec4f(a_pantalla(c), 1.0);
}

@fragment fn pieza(e: Sale) -> @location(0) vec4f {
    return de_la_pieza(e, m.ojo.xyz) * e.clase.w;
}

@fragment fn reflejada(e: Sale) -> @location(0) vec4f {
    // Solo se ve dentro de la cara del tablero.
    let abajo = vec3f(e.en.x, -e.en.y, e.en.z);
    let t = m.ojo.y / (m.ojo.y - abajo.y);
    let q = abs(mix(m.ojo.xyz, abajo, t).xz);
    if e.en.y < 0.0 || q.x > m.medida.x || q.y > m.medida.y { discard; }
    // En la madera barnizada solo se ve lo que casi toca; el mármol y el metal están más pulidos.
    let lejos = exp(-e.en.y * select(1.6, 5.5, m.foco.w < 0.5));
    return de_la_pieza(e, m.ojo.xyz * vec3f(1.0, -1.0, 1.0)) * e.clase.w * lejos;
}

// La cara del tablero en dos veces: primero la habitación que refleja y, encima de las piezas reflejadas, lo suyo.
@fragment fn brillo(e: Sale) -> @location(0) vec4f {
    let v = normalize(m.ojo.xyz - e.en);
    return vec4f(a_pantalla(cuarto(reflect(-v, vec3f(0.0, 1.0, 0.0)), 0.06) * 0.8), 1.0);
}

@fragment fn tapa(e: Sale) -> @location(0) vec4f {
    var h: Hecho;
    if m.ojo.w > 0.5 { h = puntas(e.en); } else { h = cuadros(e.en); }
    let v = normalize(m.ojo.xyz - e.en);
    let n = vec3f(0.0, 1.0, 0.0);
    let pie = al_pie(e.en.xz);
    let luz = iluminado(e.en, n) * m.foco.y;
    let c = h.color * (vec3f(1.00, 0.94, 0.84) * 1.25 * luz + vec3f(0.235, 0.245, 0.275) * pie) * mix(pie, 1.0, 0.45);
    let pulido = (1.0 - h.aspero) * h.barniz;
    let refleja = clamp(0.055 + 0.60 * pow(max(1.0 - max(v.y, 0.0), 0.0), 3.0), 0.0, 0.6) * pulido;
    return vec4f(a_pantalla(c) * (1.0 - refleja), 1.0 - refleja);
}

// La mesa no se ve: solo la sombra que le cae.
@fragment fn suelo(e: Sale) -> @location(0) vec4f {
    if m.ojo.w > 1.5 {
        let s = iluminado(e.en, vec3f(0.0, 1.0, 0.0)) * 0.60 + 0.40;
        return vec4f(0.0, 0.0, 0.0, 1.0 - s * mix(al_pie(e.en.xz), 1.0, 0.25));
    }
    let q = abs(e.en.xz) - (m.medida.xy + 0.62);
    let d = length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0);
    let cerca = exp(-max(d, 0.0) * 2.6) * 0.62;
    let s = (1.0 - iluminado(e.en, vec3f(0.0, 1.0, 0.0))) * 0.55;
    let lejos = 1.0 - smoothstep(2.0, 3.6, d);
    return vec4f(0.0, 0.0, 0.0, (1.0 - (1.0 - cerca) * (1.0 - s)) * lejos);
}
