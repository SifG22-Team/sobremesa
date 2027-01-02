//! Pinta los tableros en tres dimensiones en una lámina del tamaño de la ventana, que luego se pone como una pieza más.

use crate::mallas::{cruz, escalar, hacer, unidad, Malla, BG, BORDE, FICHA, GRUESO, MALLAS, MEDIO, V3};
use crate::mundo3::{Cuerpo, Mundo3, Tablero, CUERPO};
use bytemuck::{Pod, Zeroable};
use std::ops::Range;
use wgpu::*;

const FORMATO: TextureFormat = TextureFormat::Rgba8Unorm;
const HONDO: TextureFormat = TextureFormat::Depth32Float;
/// Puntos por los que se mira cada píxel, para que los bordes salgan lisos.
const MUESTRAS: u32 = 4;
const LADO_SOMBRA: u32 = 2048;
/// De dónde viene la luz.
const LUZ: V3 = [-0.36, 1.0, -0.34];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertice {
    en: [f32; 3],
    normal: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Puesta {
    a: [f32; 4],
    b: [f32; 4],
    c: [f32; 4],
    d: [f32; 4],
    brillo: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Datos {
    vista: [[f32; 4]; 4],
    luz: [[f32; 4]; 4],
    ojo: [f32; 4],
    foco: [f32; 4],
    medida: [f32; 4],
    casillas: [[f32; 4]; 64],
    pies: [[f32; 4]; 40],
}

const DE_VERTICE: [VertexAttribute; 2] = vertex_attr_array![0 => Float32x3, 1 => Float32x3];
const DE_PUESTA: [VertexAttribute; 5] =
    vertex_attr_array![2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4];

/// Las maneras de pintar: la sombra, lo que refleja el tablero, las piezas reflejadas, el tablero, lo demás y la mesa.
struct Tuberias {
    sombra: RenderPipeline,
    brillo: RenderPipeline,
    reflejada: RenderPipeline,
    tapa: RenderPipeline,
    pieza: RenderPipeline,
    suelo: RenderPipeline,
}

/// Una escena ya en la gráfica.
struct Sitio {
    datos: Buffer,
    grupo: BindGroup,
    de_la_sombra: BindGroup,
    puestas: Buffer,
    caben: usize,
}

pub(crate) struct Pintor3 {
    tuberias: Tuberias,
    molde: BindGroupLayout,
    molde_sombra: BindGroupLayout,
    sombra: TextureView,
    compara: Sampler,
    vertices: Buffer,
    indices: Buffer,
    /// Qué índices son de cada figura: la fina y la de las sombras y los reflejos.
    tramos: Vec<[Range<u32>; 2]>,
    sitios: Vec<Sitio>,
    tam: (u32, u32),
    color: TextureView,
    hondo: TextureView,
    pub vista: TextureView,
    /// Lo último que se pintó: si no ha cambiado, vale.
    pintado: Vec<Mundo3>,
}

fn lamina(device: &Device, tam: (u32, u32), muestras: u32, formato: TextureFormat, leida: bool) -> TextureView {
    let uso = if leida { TextureUsages::TEXTURE_BINDING } else { TextureUsages::empty() };
    let textura = device.create_texture(&TextureDescriptor {
        label: Some("tablero"),
        size: Extent3d { width: tam.0, height: tam.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: muestras,
        dimension: TextureDimension::D2,
        format: formato,
        usage: TextureUsages::RENDER_ATTACHMENT
            | uso
            | if cfg!(test) && leida && formato == FORMATO { TextureUsages::COPY_SRC } else { TextureUsages::empty() },
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    textura.create_view(&Default::default())
}

fn laminas(device: &Device, tam: (u32, u32)) -> (TextureView, TextureView, TextureView) {
    (
        lamina(device, tam, MUESTRAS, FORMATO, false),
        lamina(device, tam, MUESTRAS, HONDO, false),
        lamina(device, tam, 1, FORMATO, true),
    )
}

/// La matriz de la luz, que ve justo el tablero y lo que lleva encima.
fn de_la_luz(medio: (f32, f32)) -> [[f32; 4]; 4] {
    let dentro = unidad([-LUZ[0], -LUZ[1], -LUZ[2]]);
    let derecha = unidad(cruz(dentro, [0.0, 0.0, -1.0]));
    let arriba = cruz(derecha, dentro);
    let (x, z) = (medio.0 + BORDE + 0.9, medio.1 + BORDE + 0.9);
    let mut lados = [(f32::MAX, f32::MIN); 3];
    for p in [-x, x].into_iter().flat_map(|x| [-z, z].map(|z| (x, z))) {
        for y in [-GRUESO, 1.9] {
            for (lado, eje) in lados.iter_mut().zip([derecha, arriba, dentro]) {
                let d = escalar([p.0, y, p.1], eje);
                *lado = (lado.0.min(d), lado.1.max(d));
            }
        }
    }
    let filas: [[f32; 4]; 3] = std::array::from_fn(|i| {
        let (eje, (a, b)) = ([derecha, arriba, dentro][i], lados[i]);
        // A lo ancho y a lo alto, de -1 a 1; a lo hondo, de 0 a 1.
        let (k, resto) = if i < 2 { (2.0 / (b - a), -(a + b) / (b - a)) } else { (1.0 / (b - a), -a / (b - a)) };
        [eje[0] * k, eje[1] * k, eje[2] * k, resto]
    });
    std::array::from_fn(|c| [filas[0][c], filas[1][c], filas[2][c], if c == 3 { 1.0 } else { 0.0 }])
}

fn medio(t: Tablero) -> (f32, f32) {
    match t {
        Tablero::Cuadros => (MEDIO, MEDIO),
        Tablero::Backgammon => BG,
        Tablero::Nada => (1.9, 1.5),
    }
}

fn puesta(c: &Cuerpo) -> Puesta {
    let clase = match c.malla {
        Malla::Tapa => 1.0,
        Malla::Marco | Malla::Caja => 2.0,
        Malla::Suelo => 3.0,
        Malla::Dado => 4.0,
        _ => 0.0,
    };
    let (s, k) = c.vuelta.sin_cos();
    // Primero gira sobre sí misma y luego se tumba.
    let girar = |v: V3| -> V3 {
        let v = [v[0] * k + v[2] * s, v[1], v[2] * k - v[0] * s];
        std::array::from_fn(|i| (c.ejes[0][i] * v[0] + c.ejes[1][i] * v[1] + c.ejes[2][i] * v[2]) * c.escala)
    };
    let [a, b, e] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(girar);
    let con = |v: V3, w: f32| [v[0], v[1], v[2], w];
    Puesta { a: con(a, clase), b: con(b, c.lado), c: con(e, c.semilla), d: con(c.en, c.opaca), brillo: c.brillo }
}

impl Pintor3 {
    pub fn new(device: &Device, queue: &Queue, tam: (u32, u32)) -> Self {
        let codigo = device.create_shader_module(include_wgsl!("tablero3.wgsl"));
        let entrada = |binding, donde, ty| BindGroupLayoutEntry { binding, visibility: donde, ty, count: None };
        let uniforme =
            BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None };
        let sombras = BindingType::Texture {
            sample_type: TextureSampleType::Depth,
            view_dimension: TextureViewDimension::D2,
            multisampled: false,
        };
        let molde = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("tablero"),
            entries: &[
                entrada(0, ShaderStages::VERTEX_FRAGMENT, uniforme),
                entrada(1, ShaderStages::FRAGMENT, sombras),
                entrada(2, ShaderStages::FRAGMENT, BindingType::Sampler(SamplerBindingType::Comparison)),
            ],
        });
        let molde_sombra = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("sombra"),
            entries: &[entrada(0, ShaderStages::VERTEX_FRAGMENT, uniforme)],
        });
        let (mut vertices, mut indices, mut tramos) = (Vec::new(), Vec::new(), Vec::new());
        for malla in MALLAS {
            let s = hacer(malla);
            let base = vertices.len() as u32;
            vertices.extend(s.puntos.iter().map(|p| Vertice { en: p.en, normal: p.normal }));
            tramos.push([&s.indices, &s.de_lejos].map(|suyos| {
                let desde = indices.len() as u32;
                indices.extend(suyos.iter().map(|i| i + base));
                desde..indices.len() as u32
            }));
        }
        let subir = |bytes: &[u8], usage| {
            let b = device.create_buffer(&BufferDescriptor {
                label: Some("figuras"),
                size: bytes.len() as u64,
                usage: usage | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            queue.write_buffer(&b, 0, bytes);
            b
        };
        let (color, hondo, vista) = laminas(device, tam);
        Pintor3 {
            tuberias: Self::tuberias(device, &codigo, &molde, &molde_sombra),
            sombra: lamina(device, (LADO_SOMBRA, LADO_SOMBRA), 1, HONDO, true),
            compara: device.create_sampler(&SamplerDescriptor {
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                compare: Some(CompareFunction::LessEqual),
                ..Default::default()
            }),
            vertices: subir(bytemuck::cast_slice(&vertices), BufferUsages::VERTEX),
            indices: subir(bytemuck::cast_slice(&indices), BufferUsages::INDEX),
            tramos,
            sitios: Vec::new(),
            molde,
            molde_sombra,
            tam,
            color,
            hondo,
            vista,
            pintado: Vec::new(),
        }
    }

    fn tuberias(d: &Device, codigo: &ShaderModule, molde: &BindGroupLayout, sombra: &BindGroupLayout) -> Tuberias {
        let vertices = VertexBufferLayout {
            array_stride: size_of::<Vertice>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &DE_VERTICE,
        };
        let puestas = VertexBufferLayout {
            array_stride: size_of::<Puesta>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &DE_PUESTA,
        };
        let campos = [Some(vertices), Some(puestas)];
        // Qué punto de entrada usa, qué cara se quita, si escribe lo hondo que está y si es la sombra.
        let hacer = |vertice, pinta: Option<&str>, quita, escribe| {
            let trazado = d.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(if pinta.is_some() { molde } else { sombra })],
                immediate_size: 0,
            });
            let bias = if pinta.is_some() {
                DepthBiasState::default()
            } else {
                DepthBiasState { constant: 2, slope_scale: 2.2, clamp: 0.0 }
            };
            let destino = [Some(ColorTargetState {
                format: FORMATO,
                blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                write_mask: ColorWrites::ALL,
            })];
            d.create_render_pipeline(&RenderPipelineDescriptor {
                label: None,
                layout: Some(&trazado),
                vertex: VertexState {
                    module: codigo,
                    entry_point: Some(vertice),
                    compilation_options: Default::default(),
                    buffers: &campos,
                },
                primitive: PrimitiveState { cull_mode: quita, ..Default::default() },
                depth_stencil: Some(DepthStencilState {
                    format: HONDO,
                    depth_write_enabled: Some(escribe),
                    depth_compare: Some(CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias,
                }),
                multisample: MultisampleState {
                    count: if pinta.is_some() { MUESTRAS } else { 1 },
                    ..Default::default()
                },
                fragment: pinta.map(|entrada| FragmentState {
                    module: codigo,
                    entry_point: Some(entrada),
                    compilation_options: Default::default(),
                    targets: &destino,
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        Tuberias {
            sombra: hacer("sombra", None, None, true),
            brillo: hacer("vertice", Some("brillo"), None, false),
            reflejada: hacer("espejo", Some("reflejada"), Some(Face::Front), true),
            tapa: hacer("vertice", Some("tapa"), None, true),
            pieza: hacer("vertice", Some("pieza"), Some(Face::Back), true),
            suelo: hacer("vertice", Some("suelo"), None, false),
        }
    }

    fn sitio(&self, device: &Device, caben: usize) -> Sitio {
        let datos = device.create_buffer(&BufferDescriptor {
            label: None,
            size: size_of::<Datos>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let uniforme = BindGroupEntry { binding: 0, resource: datos.as_entire_binding() };
        let grupo = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &self.molde,
            entries: &[
                uniforme.clone(),
                BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&self.sombra) },
                BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&self.compara) },
            ],
        });
        let de_la_sombra = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &self.molde_sombra,
            entries: &[uniforme],
        });
        let puestas = device.create_buffer(&BufferDescriptor {
            label: None,
            size: (caben * size_of::<Puesta>()) as u64,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Sitio { datos, grupo, de_la_sombra, puestas, caben }
    }

    /// Cambia de tamaño si hace falta. Devuelve si la lámina es otra.
    pub fn medir(&mut self, device: &Device, tam: (u32, u32)) -> bool {
        if self.tam == tam {
            return false;
        }
        (self.color, self.hondo, self.vista) = laminas(device, tam);
        (self.tam, self.pintado) = (tam, Vec::new());
        true
    }

    /// Suelta las láminas grandes mientras no hay ningún tablero a la vista. Lo demás se queda, que cuesta prepararlo.
    pub fn soltar(&mut self, device: &Device) {
        self.medir(device, (1, 1));
    }

    /// Pinta los tableros, si han cambiado desde la última vez.
    pub fn pintar(&mut self, device: &Device, queue: &Queue, orden: &mut CommandEncoder, mundos: &[Mundo3]) {
        if self.pintado == mundos {
            return;
        }
        self.pintado = mundos.to_vec();
        for (i, mundo) in mundos.iter().enumerate() {
            let medio = medio(mundo.tablero);
            let tapa = Cuerpo { malla: Malla::Tapa, ..CUERPO };
            let marco =
                Cuerpo { malla: if mundo.tablero == Tablero::Cuadros { Malla::Marco } else { Malla::Caja }, ..CUERPO };
            let sin_tablero = mundo.tablero == Tablero::Nada;
            let y = if sin_tablero { 0.0 } else { -GRUESO };
            let suelo = Cuerpo { malla: Malla::Suelo, en: [0.0, y, 0.0], escala: 30.0, ..CUERPO };
            let desde = if sin_tablero { 3 } else { 2 };
            // Primero lo que no cambia, luego las piezas; las transparentes, al final.
            let mut cuerpos = vec![suelo, tapa, marco];
            cuerpos.extend(&mundo.cuerpos);
            cuerpos[3..].sort_by_key(|c| c.opaca < 1.0);
            let mut puestas: Vec<Puesta> = cuerpos.iter().map(puesta).collect();
            (puestas[1].a[0], puestas[1].c[2]) = (medio.0 * 2.0, medio.1 * 2.0);
            if self.sitios.len() == i {
                self.sitios.push(self.sitio(device, 64));
            }
            if self.sitios[i].caben < puestas.len() {
                self.sitios[i] = self.sitio(device, puestas.len().next_power_of_two());
            }
            let sitio = &self.sitios[i];
            queue.write_buffer(&sitio.puestas, 0, bytemuck::cast_slice(&puestas));
            queue.write_buffer(&sitio.datos, 0, bytemuck::bytes_of(&self.datos(mundo, medio)));
            {
                let mut p = orden.begin_render_pass(&RenderPassDescriptor {
                    label: Some("sombra"),
                    color_attachments: &[],
                    depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                        view: &self.sombra,
                        depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Store }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                p.set_pipeline(&self.tuberias.sombra);
                p.set_bind_group(0, &sitio.de_la_sombra, &[]);
                self.figuras(&mut p, sitio, &cuerpos, desde, true, |c| c.opaca > 0.5);
            }
            let ultima = i + 1 == mundos.len();
            let mut p = orden.begin_render_pass(&RenderPassDescriptor {
                label: Some("tablero"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &self.color,
                    depth_slice: None,
                    resolve_target: ultima.then_some(&self.vista),
                    ops: Operations {
                        load: if i == 0 { LoadOp::Clear(Color::TRANSPARENT) } else { LoadOp::Load },
                        store: if ultima { StoreOp::Discard } else { StoreOp::Store },
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.hondo,
                    depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Discard }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            let z = mundo.zona;
            let (x0, y0) = (z.x.max(0.0).floor(), z.y.max(0.0).floor());
            let (x1, y1) = ((z.x + z.w).min(self.tam.0 as f32).ceil(), (z.y + z.h).min(self.tam.1 as f32).ceil());
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            p.set_scissor_rect(x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32);
            p.set_bind_group(0, &sitio.grupo, &[]);
            let t = &self.tuberias;
            let todas = cuerpos.len();
            // Con qué se pinta y qué: la mesa, la cara del tablero o las piezas.
            let pasadas = [
                (&t.suelo, 0..1, false, true),
                (&t.brillo, 1..2, false, false),
                (&t.reflejada, 2..todas, true, false),
                (&t.tapa, 1..2, false, false),
                (&t.pieza, desde..todas, false, true),
            ];
            for (tuberia, cuales, de_lejos, _) in pasadas.into_iter().filter(|p| p.3 || !sin_tablero) {
                p.set_pipeline(tuberia);
                self.figuras(&mut p, sitio, &cuerpos[..cuales.end], cuales.start, de_lejos, |_| true);
            }
        }
    }

    /// Pinta los cuerpos a partir del número `desde`.
    fn figuras(
        &self,
        p: &mut RenderPass,
        sitio: &Sitio,
        cuerpos: &[Cuerpo],
        desde: usize,
        de_lejos: bool,
        vale: impl Fn(&Cuerpo) -> bool,
    ) {
        p.set_vertex_buffer(0, self.vertices.slice(..));
        p.set_vertex_buffer(1, sitio.puestas.slice(..));
        p.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        for (i, c) in cuerpos.iter().enumerate().skip(desde).filter(|(_, c)| vale(c)) {
            let cual = MALLAS.iter().position(|m| *m == c.malla).expect("están todas");
            p.draw_indexed(self.tramos[cual][usize::from(de_lejos)].clone(), 0, i as u32..i as u32 + 1);
        }
    }

    fn datos(&self, mundo: &Mundo3, medio: (f32, f32)) -> Datos {
        let con = |v: V3, w: f32| [v[0], v[1], v[2], w];
        let mut pies = [[0.0; 4]; 40];
        let mut n = 0;
        // Cuanto más en alto, menos oscurece y más se extiende.
        for c in mundo.cuerpos.iter().filter(|c| c.en[1] < 1.2 && c.opaca > 0.5 && c.malla != Malla::Corona).take(40) {
            let (radio, alto) = match c.malla {
                Malla::Dado => (c.escala * 0.62, c.en[1] - c.escala / 2.0),
                Malla::Ficha => (FICHA.0, c.en[1]),
                _ => (0.31, c.en[1]),
            };
            let k = 1.0 - alto.max(0.0) / 1.2;
            pies[n] = [c.en[0], c.en[2], radio * (2.1 - k), 0.62 * k * k];
            n += 1;
        }
        Datos {
            vista: mundo.camara.matriz((self.tam.0 as f32, self.tam.1 as f32)),
            luz: de_la_luz(medio),
            ojo: con(mundo.camara.ojo, mundo.tablero as u32 as f32),
            foco: con(unidad(LUZ), mundo.material as u32 as f32),
            medida: [medio.0, medio.1, n as f32, 0.0],
            casillas: mundo.casillas,
            pies,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::cuadro::Caja;
    use crate::mundo3::{Camara, Material};
    use crate::pintor::pedir_grafica;

    /// Para mirar cómo quedan las figuras: `FIGURAS=carpeta cargo test -p sobremesa se_ven_las_figuras -- --ignored`.
    #[test]
    #[ignore = "deja imágenes en una carpeta"]
    fn se_ven_las_figuras() {
        let carpeta = std::env::var("FIGURAS").expect("hace falta una carpeta en FIGURAS");
        let instancia = Instance::new(InstanceDescriptor::new_without_display_handle());
        let (_, device, queue) = pedir_grafica(&instancia, None).unwrap();
        let tam = (1600u32, 1100u32);
        let mut pintor = Pintor3::new(&device, &queue, tam);
        let salida = [
            Malla::Torre,
            Malla::Caballo,
            Malla::Alfil,
            Malla::Dama,
            Malla::Rey,
            Malla::Alfil,
            Malla::Caballo,
            Malla::Torre,
        ];
        for (n, material) in Material::TODOS.into_iter().enumerate() {
            for cerca in [false, true] {
                let mut cuerpos = Vec::new();
                for (x, malla) in salida.into_iter().enumerate() {
                    for (z, malla, lado) in
                        [(7, malla, 0.0), (6, Malla::Peon, 0.0), (1, Malla::Peon, 1.0), (0, malla, 1.0)]
                    {
                        let en = [x as f32 - 3.5, 0.0, z as f32 - 3.5];
                        let mira = match malla {
                            Malla::Caballo if x < 4 => -0.95,
                            Malla::Caballo => 0.95,
                            _ => 0.0,
                        };
                        let vuelta = (std::f32::consts::FRAC_PI_2 + mira) * if lado > 0.5 { -1.0 } else { 1.0 };
                        cuerpos.push(Cuerpo { malla, en, lado, vuelta, semilla: (x + z * 8) as f32, ..CUERPO });
                    }
                }
                let zona = Caja::new(40.0, 40.0, 1520.0, 1020.0);
                let m = if cerca { 1.9 } else { 4.62 };
                let z0 = if cerca { 1.9 } else { -m };
                let puntos: Vec<V3> =
                    [-m, m].into_iter().flat_map(|x| [[x, 0.0, z0], [x, 0.0, 4.62], [x, 1.6, z0]]).collect();
                let camara = Camara::encajar([0.0; 3], 17.0, if cerca { 0.55 } else { 0.86 }, 0.0, zona, &puntos);
                let mut casillas = [[0.0; 4]; 64];
                casillas[28] = [0.35, 0.75, 0.30, 0.9];
                let todo = Caja::new(0.0, 0.0, tam.0 as f32, tam.1 as f32);
                let mundo = Mundo3 { camara, zona: todo, tablero: Tablero::Cuadros, material, cuerpos, casillas };
                let mut orden = device.create_command_encoder(&Default::default());
                pintor.pintar(&device, &queue, &mut orden, &[mundo]);
                let fila = (tam.0 * 4).next_multiple_of(256);
                let buffer = device.create_buffer(&BufferDescriptor {
                    label: None,
                    size: (fila * tam.1) as u64,
                    usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                orden.copy_texture_to_buffer(
                    pintor.vista.texture().as_image_copy(),
                    TexelCopyBufferInfo {
                        buffer: &buffer,
                        layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(fila), rows_per_image: None },
                    },
                    Extent3d { width: tam.0, height: tam.1, depth_or_array_layers: 1 },
                );
                queue.submit([orden.finish()]);
                buffer.slice(..).map_async(MapMode::Read, |r| r.unwrap());
                device.poll(PollType::wait_indefinitely()).unwrap();
                let datos = buffer.slice(..).get_mapped_range().unwrap();
                // Sobre un color de mesa, que es como se verá.
                let fondo = [26.0, 46.0, 40.0];
                let rgb: Vec<u8> = datos
                    .chunks(fila as usize)
                    .flat_map(|f| f[..tam.0 as usize * 4].chunks(4))
                    .flat_map(|p| {
                        let a = 1.0 - p[3] as f32 / 255.0;
                        [0, 1, 2].map(|i| (p[i] as f32 + fondo[i] * a).min(255.0) as u8)
                    })
                    .collect();
                let f =
                    std::fs::File::create(format!("{carpeta}/{n}{}.png", if cerca { "-cerca" } else { "" })).unwrap();
                let mut png = png::Encoder::new(f, tam.0, tam.1);
                png.set_color(png::ColorType::Rgb);
                png.write_header().unwrap().write_image_data(&rgb).unwrap();
            }
        }
    }
}
