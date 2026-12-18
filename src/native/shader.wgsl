// WGSL port of the guide pass of upstream's preview.metal. The uniform and the
// triangle layout match scene.rs: Camera is 128 bytes, Triangle is 44.

struct Camera {
    origin: vec4<f32>,
    forward: vec4<f32>,
    horizontal: vec4<f32>,
    vertical: vec4<f32>,
    sun: vec4<f32>,
    horizon: vec4<f32>,
    zenith: vec4<f32>,
    settings: vec4<u32>, // layer, shadow flag, reserved, reserved
}

struct Triangle {
    ax: f32, ay: f32, az: f32, paint: u32,
    bx: f32, by: f32, bz: f32, group: u32,
    cx: f32, cy: f32, cz: f32,
}

@group(0) @binding(0) var<uniform> c: Camera;
@group(0) @binding(1) var<storage, read> triangles: array<Triangle>;

struct Vertex {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) rgb: vec3<f32>,
    @location(1) @interpolate(flat) group: u32,
}

@vertex
fn background_vertex(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(select(-1.0, 3.0, index == 2u), select(-1.0, 3.0, index == 1u), 0.0, 1.0);
}

@fragment
fn background_pixel(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let pixel = p.xy - 0.5 - 0.5 * vec2<f32>(c.horizon.w, c.zenith.w);
    let altitude = c.forward.y + (c.horizontal.y * pixel.x - c.vertical.y * pixel.y) / c.horizontal.w;
    return vec4<f32>(floor(mix(c.horizon.rgb, c.zenith.rgb, saturate(altitude * 1.8))) / 255.0, 1.0);
}

fn project_point(p: vec3<f32>) -> vec4<f32> {
    let d = p - c.origin.xyz;
    let z = dot(d, c.forward.xyz);
    var xy = vec2<f32>(dot(d, c.horizontal.xyz), dot(d, c.vertical.xyz)) * c.horizontal.w;
    xy += vec2<f32>(0.5, -0.5) * z;
    return vec4<f32>(xy * 2.0 / vec2<f32>(c.horizon.w, c.zenith.w), c.forward.w, z);
}

fn cast_shadow(p: vec3<f32>) -> vec3<f32> {
    return p - c.sun.xyz * (p.y / c.sun.y) + vec3<f32>(0.0, 0.004, 0.0);
}

fn behind_camera(p: vec3<f32>) -> bool {
    return dot(cast_shadow(p) - c.origin.xyz, c.forward.xyz) < c.forward.w;
}

@vertex
fn scene_vertex(@builtin(vertex_index) index: u32) -> Vertex {
    let tri = triangles[index / 3u];
    let corner = index % 3u;
    let a = vec3<f32>(tri.ax, tri.ay, tri.az);
    let b = vec3<f32>(tri.bx, tri.by, tri.bz);
    let d = vec3<f32>(tri.cx, tri.cy, tri.cz);
    let p = select(select(d, b, corner == 1u), a, corner == 0u);
    let g = tri.group;
    var v: Vertex;
    if c.settings.y != 0u {
        v.group = 0u;
        v.rgb = vec3<f32>(74.0, 73.0, 76.0);
        var reject = g <= 1u || g == 11u || g == 10u || g == 13u || a.y > 9.0 || a.y < 0.015;
        reject = reject || behind_camera(a) || behind_camera(b) || behind_camera(d);
        v.position = select(project_point(cast_shadow(p)), vec4<f32>(0.0, 0.0, 0.0, -1.0), reject);
    } else {
        v.group = g;
        v.position = project_point(p);
        let k = tri.paint;
        v.rgb = vec3<f32>(f32((k >> 16u) & 255u), f32((k >> 8u) & 255u), f32(k & 255u));
        if k < 0x1000000u {
            var n = cross(b - a, d - a);
            n /= max(length(n), 1.0e-10);
            if dot(n, a - c.origin.xyz) > 0.0 {
                n = -n;
            }
            v.rgb = v.rgb * (0.52 + 0.14 * n.y + 0.47 * max(0.0, dot(n, c.sun.xyz))) + vec3<f32>(3.0, 5.0, 8.0);
        }
    }
    return v;
}

@fragment
fn scene_pixel(v: Vertex) -> @location(0) vec4<f32> {
    let z = c.forward.w / max(v.position.z, 1.0e-12);
    var haze = z / (z + c.vertical.w);
    haze = haze * haze * (2.0 - haze);
    if v.group == 0u {
        haze = saturate(1.7 * haze);
    }
    return vec4<f32>(floor(mix(v.rgb, c.horizon.rgb, haze)) / 255.0, 1.0);
}
