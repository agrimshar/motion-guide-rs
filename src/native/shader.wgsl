// WGSL port of upstream's preview.metal passes. The uniform and the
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
    @location(2) @interpolate(linear) weights: vec3<f32>,
}

@vertex
fn background_vertex(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(select(-1.0, 3.0, index == 2u), select(-1.0, 3.0, index == 1u), 0.0, 1.0);
}

@fragment
fn background_pixel(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    if c.settings.x == 1u { return vec4<f32>(0.043, 0.064, 0.081, 1.0); }
    if c.settings.x > 1u { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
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
    v.weights = select(select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 1.0, 0.0), corner == 1u), vec3<f32>(1.0, 0.0, 0.0), corner == 0u);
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

fn label_color(g: u32) -> vec3<f32> {
    if g == 0u || g == 11u { return vec3<f32>(0.0); }
    if g == 1u { return vec3<f32>(0.10, 0.15, 0.2); }
    if g == 2u || g == 3u { return vec3<f32>(0.86, 0.28, 0.17); }
    if g >= 4u && g <= 7u { return vec3<f32>(1.0, 0.795, 0.425); }
    if g == 8u { return vec3<f32>(0.16, 0.85, 0.83); }
    if g == 9u { return vec3<f32>(0.18, 0.47, 0.74); }
    if g == 10u || g == 14u { return vec3<f32>(0.51, 0.30, 0.64); }
    if g == 12u { return vec3<f32>(0.32, 0.58, 0.67); }
    return vec3<f32>(0.94, 0.46, 0.13);
}

@fragment
fn scene_pixel(v: Vertex) -> @location(0) vec4<f32> {
    let z = c.forward.w / max(v.position.z, 1.0e-12);
    if c.settings.x == 1u {
        let edges = v.weights / max(fwidth(v.weights), vec3<f32>(0.000001));
        let d = min(edges.x, min(edges.y, edges.z));
        let actor = v.group >= 2u && v.group <= 9u;
        let fade = 1.0 - 0.94 * smoothstep(1.5, 6.0, z / c.origin.w);
        let strength = (1.0 - smoothstep(0.10, select(0.72, 1.15, actor), d)) * fade;
        let ink = mix(vec3<f32>(0.025, 0.049, 0.059), vec3<f32>(0.063, 0.109, 0.125), saturate(v.rgb.r / 235.0));
        let lines = select(vec3<f32>(0.28, 0.46, 0.53), mix(label_color(v.group), vec3<f32>(0.93, 0.96, 1.0), 0.47), actor);
        return vec4<f32>(mix(ink, lines, select(0.58, 0.87, actor) * strength), 1.0);
    }
    if c.settings.x == 2u {
        let value = 1.0 / (1.0 + pow(abs(z / (c.origin.w * 1.07)), 2.4));
        return vec4<f32>(vec3<f32>(value), 1.0);
    }
    if c.settings.x == 3u { return vec4<f32>(label_color(v.group), 1.0); }
    var haze = z / (z + c.vertical.w);
    haze = haze * haze * (2.0 - haze);
    if v.group == 0u {
        haze = saturate(1.7 * haze);
    }
    return vec4<f32>(floor(mix(v.rgb, c.horizon.rgb, haze)) / 255.0, 1.0);
}
