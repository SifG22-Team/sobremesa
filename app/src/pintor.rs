//! Lleva la escena a la tarjeta gráfica. Vale igual para la ventana que para una imagen sin ventana.

use crate::arte::{lamina, Baraja, Letras, Mesa, Peso};
use crate::cuadro::{Clase, Cosa, Texto};
use crate::escena::Escena;
use bytemuck::{Pod, Zeroable};
use resvg::tiny_skia::Pixmap;
use std::collections::HashMap;
use std::rc::Rc;
use wgpu::*;

const LETRA: f32 = 5.0;
const DIBUJO: f32 = 7.0;
/// Lado de la lámina donde se guardan los textos ya pintados.
const LADO: u32 = 2048;
/// El velo es la misma mesa, más pequeño y con menos detalle: hace de cristal esmerilado.
const REDUCIR: u32 = 6;
/// Las mesas en pequeño, para elegirlas: tres por fila.
const MINI: (u32, u32) = (288, 162);

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Cruda {
    centro: [f32; 2],
    medio: [f32; 2],
    uv: [f32; 4],
    tinte: [f32; 4],
    forma: [f32; 4],
    extra: [f32; 4],
}

const CAMPOS: [VertexAttribute; 6] =
    vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4];

#[derive(Clone, Copy)]
struct Rotulo {
    uv: [f32; 4],
    tam: (f32, f32),
    base: f32,
}

pub struct Pintor {
    pub device: Device,
    pub queue: Queue,
    letras: Rc<Letras>,
    tuberia_mesa: RenderPipeline,
    tuberia: RenderPipeline,
    tuberias_velo: [RenderPipeline; 2],
    molde: BindGroupLayout,
    molde_velo: BindGroupLayout,
    formato: TextureFormat,
    muestra: Sampler,
    mundo: Buffer,
    /// Los datos de la mesa nítida y los del velo.
    mesas: [(Buffer, BindGroup); 2],
    piezas: Buffer,
    caben: usize,
    rotulos: Texture,
    minis: TextureView,
    /// Cuánto se mueve cada pasada del desenfoque: al reducir, a lo ancho y a lo alto.
    saltos: [Buffer; 3],
    pintados: HashMap<(String, u32, Peso), Option<Rotulo>>,
    libre: (u32, u32, u32),
    /// Veces que se ha llenado la lámina de textos.
    llenas: u32,
    fondo: Option<Fondo>,
}

/// Lo que depende del tamaño de la ventana y de la baraja.
struct Fondo {
    tam: (u32, u32),
    carta: (u32, Baraja),
    /// Con qué luz y qué mesa está pintado.
    pintado: (f32, Option<Mesa>),
    vistas: [TextureView; 2],
    cartas: TextureView,
    sitios: Vec<[f32; 4]>,
    grupo: BindGroup,
    /// Para los paneles: todo lo de detrás ya pintado, y dos pequeñas donde desenfocarlo.
    detras: TextureView,
    velos: [TextureView; 2],
    grupos_velo: [BindGroup; 3],
    grupo_encima: BindGroup,
}

pub fn pedir_grafica(
    instancia: &Instance,
    superficie: Option<&Surface<'_>>,
) -> Result<(Adapter, Device, Queue), String> {
    let opciones = RequestAdapterOptions {
        // Un solitario no necesita la gráfica grande de un portátil.
        power_preference: PowerPreference::LowPower,
        compatible_surface: superficie,
        ..Default::default()
    };
    let adaptador = pollster::block_on(instancia.request_adapter(&opciones)).map_err(|e| e.to_string())?;
    let limites = Limits::downlevel_defaults().using_resolution(adaptador.limits());
    let pedido = DeviceDescriptor { required_limits: limites, ..Default::default() };
    let (device, queue) = pollster::block_on(adaptador.request_device(&pedido)).map_err(|e| e.to_string())?;
    Ok((adaptador, device, queue))
}

fn textura(device: &Device, w: u32, h: u32, uso: TextureUsages) -> Texture {
    textura_de(device, w, h, uso, TextureFormat::Rgba8Unorm)
}

fn textura_de(device: &Device, w: u32, h: u32, uso: TextureUsages, formato: TextureFormat) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: formato,
        usage: uso | TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

fn subir(queue: &Queue, textura: &Texture, x: u32, y: u32, p: &Pixmap) {
    queue.write_texture(
        TexelCopyTextureInfo {
            texture: textura,
            mip_level: 0,
            origin: Origin3d { x, y, z: 0 },
            aspect: TextureAspect::All,
        },
        p.data(),
        TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(p.width() * 4), rows_per_image: None },
        Extent3d { width: p.width(), height: p.height(), depth_or_array_layers: 1 },
    );
}

fn pase<'a>(orden: &'a mut CommandEncoder, vista: &TextureView) -> RenderPass<'a> {
    orden.begin_render_pass(&RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(RenderPassColorAttachment {
            view: vista,
            depth_slice: None,
            resolve_target: None,
            ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Store },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

impl Pintor {
    pub fn new(device: Device, queue: Queue, formato: TextureFormat, letras: Rc<Letras>) -> Self {
        let codigo_mesa = device.create_shader_module(include_wgsl!("mesa.wgsl"));
        let codigo = device.create_shader_module(include_wgsl!("piezas.wgsl"));
        let codigo_velo = device.create_shader_module(include_wgsl!("velo.wgsl"));
        let uniforme = |binding| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::VERTEX_FRAGMENT,
            ty: BindingType::Buffer {
                ty: BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let imagen = |binding| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: true },
                view_dimension: TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let suave = BindGroupLayoutEntry {
            binding: 1,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Sampler(SamplerBindingType::Filtering),
            count: None,
        };
        let molde_mesa = device
            .create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some("mesa"), entries: &[uniforme(0)] });
        let molde = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("piezas"),
            entries: &[uniforme(0), suave, imagen(2), imagen(3), imagen(4), imagen(5), imagen(6)],
        });
        let molde_velo = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("velo"),
            entries: &[uniforme(0), suave, imagen(2)],
        });
        let tuberia =
            |codigo: &ShaderModule, entrada, molde: &BindGroupLayout, formato, mezcla, topologia, campos: &[_]| {
                let trazado = device.create_pipeline_layout(&PipelineLayoutDescriptor {
                    label: None,
                    bind_group_layouts: &[Some(molde)],
                    immediate_size: 0,
                });
                device.create_render_pipeline(&RenderPipelineDescriptor {
                    label: None,
                    layout: Some(&trazado),
                    vertex: VertexState {
                        module: codigo,
                        entry_point: Some("vertice"),
                        compilation_options: Default::default(),
                        buffers: campos,
                    },
                    primitive: PrimitiveState { topology: topologia, ..Default::default() },
                    depth_stencil: None,
                    multisample: Default::default(),
                    fragment: Some(FragmentState {
                        module: codigo,
                        entry_point: Some(entrada),
                        compilation_options: Default::default(),
                        targets: &[Some(ColorTargetState {
                            format: formato,
                            blend: mezcla,
                            write_mask: ColorWrites::ALL,
                        })],
                    }),
                    multiview_mask: None,
                    cache: None,
                })
            };
        let datos = |tam| {
            device.create_buffer(&BufferDescriptor {
                label: None,
                size: tam,
                usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let mesa_nueva = || {
            let buffer = datos(16);
            let grupo = device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &molde_mesa,
                entries: &[BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() }],
            });
            (buffer, grupo)
        };
        let mesas = [mesa_nueva(), mesa_nueva()];
        let solido = PrimitiveTopology::TriangleList;
        let tuberia_mesa = tuberia(&codigo_mesa, "pintar", &molde_mesa, TextureFormat::Rgba8Unorm, None, solido, &[]);
        let minis =
            textura(&device, MINI.0 * 3, MINI.1 * 2, TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default());
        let mut orden = device.create_command_encoder(&Default::default());
        {
            let mut p = pase(&mut orden, &minis);
            p.set_pipeline(&tuberia_mesa);
            for i in 0..Mesa::TODAS.len() as u32 {
                let (buffer, grupo) = mesa_nueva();
                let valores = [6.0, 0.6, MINI.0 as f32 / MINI.1 as f32, i as f32];
                queue.write_buffer(&buffer, 0, bytemuck::cast_slice(&valores));
                let (x, y) = ((i % 3 * MINI.0) as f32, (i / 3 * MINI.1) as f32);
                p.set_viewport(x, y, MINI.0 as f32, MINI.1 as f32, 0.0, 1.0);
                p.set_bind_group(0, &grupo, &[]);
                p.draw(0..3, 0..1);
            }
        }
        queue.submit([orden.finish()]);
        let campos = VertexBufferLayout {
            array_stride: size_of::<Cruda>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &CAMPOS,
        };
        Pintor {
            tuberias_velo: ["reducir", "difuminar"]
                .map(|entrada| tuberia(&codigo_velo, entrada, &molde_velo, formato, None, solido, &[])),
            tuberia: tuberia(
                &codigo,
                "pintar",
                &molde,
                formato,
                Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                PrimitiveTopology::TriangleStrip,
                &[Some(campos)],
            ),
            tuberia_mesa,
            molde_velo,
            formato,
            minis,
            saltos: [0, 1, 2].map(|_| datos(16)),
            llenas: 0,
            muestra: device.create_sampler(&SamplerDescriptor {
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                ..Default::default()
            }),
            mundo: datos(32),
            piezas: Self::sitio_para(&device, 256),
            caben: 256,
            rotulos: textura(&device, LADO, LADO, TextureUsages::COPY_DST),
            pintados: HashMap::new(),
            libre: (0, 0, 0),
            fondo: None,
            mesas,
            molde,
            letras,
            device,
            queue,
        }
    }

    fn sitio_para(device: &Device, n: usize) -> Buffer {
        device.create_buffer(&BufferDescriptor {
            label: Some("piezas"),
            size: (n * size_of::<Cruda>()) as u64,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn preparar(&mut self, escena: &Escena, tam: (u32, u32)) {
        let carta = (escena.ancho_carta().max(8.0) as u32, escena.ajustes.baraja);
        let vale = |f: &Fondo| f.tam == tam && f.carta == carta;
        if self.fondo.as_ref().is_some_and(vale) {
            return;
        }
        let anterior = self.fondo.take();
        let (cartas, sitios) = match anterior {
            Some(f) if f.carta == carta => (f.cartas, f.sitios),
            _ => {
                let l = lamina(&self.letras, carta.1, carta.0);
                let t = textura(&self.device, l.imagen.width(), l.imagen.height(), TextureUsages::COPY_DST);
                subir(&self.queue, &t, 0, 0, &l.imagen);
                (t.create_view(&Default::default()), l.sitios)
            }
        };
        let vistas = [1, REDUCIR].map(|n| {
            let uso = TextureUsages::RENDER_ATTACHMENT;
            textura(&self.device, (tam.0 / n).max(1), (tam.1 / n).max(1), uso).create_view(&Default::default())
        });
        let ver = |n: u32| {
            let uso = TextureUsages::RENDER_ATTACHMENT;
            let (w, h) = ((tam.0 / n).max(1), (tam.1 / n).max(1));
            textura_de(&self.device, w, h, uso, self.formato).create_view(&Default::default())
        };
        let (detras, velos) = (ver(1), [ver(REDUCIR), ver(REDUCIR)]);
        let pequena = ((tam.0 / REDUCIR).max(1) as f32, (tam.1 / REDUCIR).max(1) as f32);
        let saltos = [[1.0 / tam.0 as f32, 1.0 / tam.1 as f32], [1.0 / pequena.0, 0.0], [0.0, 1.0 / pequena.1]];
        for (buffer, [x, y]) in self.saltos.iter().zip(saltos) {
            self.queue.write_buffer(buffer, 0, bytemuck::cast_slice(&[x, y, 0.0, 0.0]));
        }
        let rotulos = self.rotulos.create_view(&Default::default());
        let imagen = |binding, vista| BindGroupEntry { binding, resource: BindingResource::TextureView(vista) };
        let suave = BindGroupEntry { binding: 1, resource: BindingResource::Sampler(&self.muestra) };
        let grupo_de = |mesa, velo| {
            self.device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &self.molde,
                entries: &[
                    BindGroupEntry { binding: 0, resource: self.mundo.as_entire_binding() },
                    suave.clone(),
                    imagen(2, mesa),
                    imagen(3, velo),
                    imagen(4, &cartas),
                    imagen(5, &rotulos),
                    imagen(6, &self.minis),
                ],
            })
        };
        let grupo_velo = |salto: usize, de| {
            self.device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &self.molde_velo,
                entries: &[
                    BindGroupEntry { binding: 0, resource: self.saltos[salto].as_entire_binding() },
                    suave.clone(),
                    imagen(2, de),
                ],
            })
        };
        let (grupo, grupo_encima) = (grupo_de(&vistas[0], &vistas[1]), grupo_de(&detras, &velos[0]));
        let grupos_velo = [grupo_velo(0, &detras), grupo_velo(1, &velos[0]), grupo_velo(2, &velos[1])];
        self.fondo = Some(Fondo {
            tam,
            carta,
            pintado: (0.0, None),
            vistas,
            cartas,
            sitios,
            grupo,
            detras,
            velos,
            grupos_velo,
            grupo_encima,
        });
    }

    fn rotulo(&mut self, t: &Texto) -> Option<Rotulo> {
        let cuerpo = (t.cuerpo * 4.0).round();
        let clave = (t.texto.clone(), cuerpo as u32, t.peso);
        if let Some(r) = self.pintados.get(&clave) {
            return *r;
        }
        let pintado =
            self.letras.pintar(&t.texto, cuerpo / 4.0, t.peso).filter(|p| p.width() < LADO && p.height() < LADO);
        let rotulo = pintado.map(|p| {
            let (mut x, mut y, mut fila) = self.libre;
            if x + p.width() + 2 > LADO {
                (x, y, fila) = (0, y + fila, 0);
            }
            if y + p.height() + 2 > LADO {
                // Lleno: se empieza de nuevo. Lo que haga falta se vuelve a pintar.
                self.pintados.clear();
                self.llenas += 1;
                (x, y, fila) = (0, 0, 0);
            }
            subir(&self.queue, &self.rotulos, x, y, &p);
            self.libre = (x + p.width() + 2, y, fila.max(p.height() + 2));
            let l = LADO as f32;
            let tam = (p.width() as f32, p.height() as f32);
            Rotulo { uv: [x as f32 / l, y as f32 / l, tam.0 / l, tam.1 / l], tam, base: (cuerpo / 4.0).round() }
        });
        self.pintados.insert(clave, rotulo);
        rotulo
    }

    pub fn pintar(&mut self, escena: &Escena, vista: &TextureView, tam: (u32, u32), escala: f32) {
        self.preparar(escena, tam);
        let cuadro = escena.cuadro();
        // Si la lámina de textos se llena a mitad, los ya colocados en este cuadro no valen: se repite.
        let (mut crudas, mut corte);
        loop {
            let antes = self.llenas;
            (crudas, corte) = self.crudas(&cuadro.cosas, cuadro.corte);
            if self.llenas == antes || self.llenas > antes + 1 {
                break;
            }
        }
        if crudas.len() > self.caben {
            self.caben = crudas.len().next_power_of_two();
            self.piezas = Self::sitio_para(&self.device, self.caben);
        }
        self.queue.write_buffer(&self.piezas, 0, bytemuck::cast_slice(&crudas));
        let mundo = [
            tam.0 as f32,
            tam.1 as f32,
            escena.luz.0,
            escena.luz.1,
            escena.ancho_carta(),
            escena.avance,
            escala.max(1.0),
            0.0,
        ];
        self.queue.write_buffer(&self.mundo, 0, bytemuck::cast_slice(&mundo));

        let mut orden = self.device.create_command_encoder(&Default::default());
        let fondo = self.fondo.as_mut().expect("recién preparado");
        // La mesa solo se vuelve a pintar si ha cambiado o ha crecido la luz.
        let como = (escena.avance, Some(escena.ajustes.mesa));
        if fondo.pintado != como {
            fondo.pintado = como;
            for ((datos, grupo), (vista, detalle)) in self.mesas.iter().zip(fondo.vistas.iter().zip([6.0f32, 0.0])) {
                let valores = [detalle, escena.avance, tam.0 as f32 / tam.1 as f32, escena.ajustes.mesa as u32 as f32];
                self.queue.write_buffer(datos, 0, bytemuck::cast_slice(&valores));
                let mut p = pase(&mut orden, vista);
                p.set_pipeline(&self.tuberia_mesa);
                p.set_bind_group(0, grupo, &[]);
                p.draw(0..3, 0..1);
            }
        }
        let total = crudas.len() as u32;
        let mut poner = |vista: &TextureView, tandas: &[(&BindGroup, std::ops::Range<u32>)]| {
            let mut p = pase(&mut orden, vista);
            p.set_pipeline(&self.tuberia);
            p.set_vertex_buffer(0, self.piezas.slice(..));
            for (grupo, piezas) in tandas {
                p.set_bind_group(0, *grupo, &[]);
                p.draw(0..4, piezas.clone());
            }
        };
        let Some(corte) = corte else {
            poner(vista, &[(&fondo.grupo, 0..total)]);
            self.queue.submit([orden.finish()]);
            return;
        };
        // Con un panel abierto, lo de detrás se pinta aparte y se desenfoca para verlo a través del cristal.
        poner(&fondo.detras, &[(&fondo.grupo, 0..corte)]);
        for (pasada, a) in [(0, 0), (1, 1), (2, 0), (1, 1), (2, 0)] {
            let mut p = pase(&mut orden, &fondo.velos[a]);
            p.set_pipeline(&self.tuberias_velo[usize::from(pasada > 0)]);
            p.set_bind_group(0, &fondo.grupos_velo[pasada], &[]);
            p.draw(0..3, 0..1);
        }
        let mut p = pase(&mut orden, vista);
        p.set_pipeline(&self.tuberia);
        p.set_vertex_buffer(0, self.piezas.slice(..));
        p.set_bind_group(0, &fondo.grupo_encima, &[]);
        // La primera pieza es la mesa: aquí pinta lo de detrás, que ya la lleva.
        p.draw(0..4, 0..1);
        p.draw(0..4, corte..total);
        drop(p);
        self.queue.submit([orden.finish()]);
    }

    /// Lo que se le manda a la gráfica, y dónde empieza lo que va por encima del cristal.
    fn crudas(&mut self, cosas: &[Cosa], corte: Option<usize>) -> (Vec<Cruda>, Option<u32>) {
        let mut crudas = Vec::with_capacity(cosas.len());
        let mut donde = None;
        for (i, cosa) in cosas.iter().enumerate() {
            if corte == Some(i) {
                donde = Some(crudas.len() as u32);
            }
            match cosa {
                Cosa::Pieza(p) => {
                    let sitios = &self.fondo.as_ref().expect("recién preparado").sitios;
                    let uv = match p.clase {
                        Clase::Muestra => [(p.dibujo % 3) as f32 / 3.0, (p.dibujo / 3) as f32 / 2.0, 1.0 / 3.0, 0.5],
                        Clase::Cara | Clase::Dorso => sitios[p.dibujo],
                        _ => [0.0; 4],
                    };
                    crudas.push(Cruda {
                        centro: p.centro.into(),
                        medio: p.medio.into(),
                        uv,
                        tinte: p.tinte,
                        forma: [p.clase as u32 as f32, p.radio, p.giro, p.vuelta],
                        extra: [p.opaca, p.realce, 0.0, 0.0],
                    });
                }
                Cosa::Texto(t) if !t.texto.is_empty() && t.color[3] > 0.0 => {
                    let Some(r) = self.rotulo(t) else { continue };
                    let dibujo = t.peso == Peso::Dibujo;
                    let en = if dibujo { t.en } else { (t.en.0 - 2.0, t.en.1 - r.base) };
                    crudas.push(Cruda {
                        centro: [en.0.round() + r.tam.0 / 2.0, en.1.round() + r.tam.1 / 2.0],
                        medio: [r.tam.0 / 2.0, r.tam.1 / 2.0],
                        uv: r.uv,
                        tinte: t.color,
                        forma: [if dibujo { DIBUJO } else { LETRA }, 0.0, 0.0, 1.0],
                        extra: [if dibujo { t.color[3] } else { 1.0 }, 0.0, 0.0, 0.0],
                    });
                }
                Cosa::Texto(_) => {}
            }
        }
        // Si detrás del corte no hay nada que se vea, no hace falta desenfocar.
        (crudas, donde)
    }
}
