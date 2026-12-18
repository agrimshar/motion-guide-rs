// This is the Metal equivalent of preview.hlsl. Buffer layouts match api.hpp.
#include <metal_stdlib>
using namespace metal;

struct Camera {
    float4 origin, forward, horizontal, vertical, sun, horizon, zenith;
    uint4 settings; // layer, shadow flag, reserved, reserved
};
struct Triangle {
    packed_float3 a;
    uint paint;
    packed_float3 b;
    uint group;
    packed_float3 c;
};
static_assert(sizeof(Triangle) == 44, "Triangle must match the C++ layout");
static_assert(sizeof(Camera) == 128, "Camera must match the C++ layout");

struct Vertex {
    float4 position [[position]];
    float3 rgb [[flat]];
    uint group [[flat]];
    float3 weights [[center_no_perspective]];
};

vertex float4 backgroundVertex(uint index [[vertex_id]]) {
    return float4(index == 2 ? 3.f : -1.f, index == 1 ? 3.f : -1.f, 0.f, 1.f);
}
fragment float4 backgroundPixel(float4 p [[position]], constant Camera& c [[buffer(1)]]) {
    if (c.settings.x == 1) return float4(.043f,.064f,.081f,1.f);
    if (c.settings.x > 1) return float4(0.f,0.f,0.f,1.f);
    float2 pixel = p.xy - .5f - .5f*float2(c.horizon.w,c.zenith.w);
    float altitude = c.forward.y + (c.horizontal.y*pixel.x - c.vertical.y*pixel.y)/c.horizontal.w;
    return float4(floor(mix(c.horizon.rgb,c.zenith.rgb,saturate(altitude*1.8f)))/255.f,1.f);
}

static float4 projectPoint(float3 p, constant Camera& c) {
    float3 d = p - c.origin.xyz;
    float z = dot(d,c.forward.xyz);
    float2 xy = float2(dot(d,c.horizontal.xyz), dot(d,c.vertical.xyz))*c.horizontal.w;
    xy += float2(.5f,-.5f)*z;
    return float4(xy*2.f/float2(c.horizon.w,c.zenith.w), c.forward.w, z);
}
static float3 castShadow(float3 p, constant Camera& c) {
    return p - c.sun.xyz*(p.y/c.sun.y) + float3(0.f,.004f,0.f);
}

vertex Vertex sceneVertex(uint index [[vertex_id]],
                          const device Triangle* triangles [[buffer(0)]],
                          constant Camera& c [[buffer(1)]]) {
    const device Triangle& tri = triangles[index/3];
    uint corner = index % 3;
    float3 a = tri.a, b = tri.b, d = tri.c;
    float3 p = corner == 0 ? a : (corner == 1 ? b : d);
    Vertex v;
    v.weights = corner == 0 ? float3(1,0,0) : (corner == 1 ? float3(0,1,0) : float3(0,0,1));
    uint g = tri.group;
    if (c.settings.y != 0) {
        v.group = 0;
        v.rgb = float3(74,73,76);
        bool reject = g <= 1 || g == 11 || g == 10 || g == 13 || a.y > 9.f || a.y < .015f;
        reject = reject || dot(castShadow(a,c)-c.origin.xyz,c.forward.xyz)<c.forward.w
                        || dot(castShadow(b,c)-c.origin.xyz,c.forward.xyz)<c.forward.w
                        || dot(castShadow(d,c)-c.origin.xyz,c.forward.xyz)<c.forward.w;
        v.position = reject ? float4(0.f,0.f,0.f,-1.f) : projectPoint(castShadow(p,c),c);
    } else {
        v.group = g;
        v.position = projectPoint(p,c);
        uint k = tri.paint;
        v.rgb = float3((k>>16)&255u,(k>>8)&255u,k&255u);
        if (k < 0x1000000u) {
            float3 n = cross(b-a,d-a);
            n /= max(length(n),1.e-10f);
            if (dot(n,a-c.origin.xyz) > 0.f) n = -n;
            v.rgb = v.rgb*(.52f+.14f*n.y+.47f*max(0.f,dot(n,c.sun.xyz))) + float3(3,5,8);
        }
    }
    return v;
}

static float3 labelColor(uint g) {
    if (g == 0 || g == 11) return float3(0);
    if (g == 1) return float3(.10f,.15f,.2f);
    if (g == 2 || g == 3) return float3(.86f,.28f,.17f);
    if (g >= 4 && g <= 7) return float3(1.f,.795f,.425f);
    if (g == 8) return float3(.16f,.85f,.83f);
    if (g == 9) return float3(.18f,.47f,.74f);
    if (g == 10 || g == 14) return float3(.51f,.30f,.64f);
    if (g == 12) return float3(.32f,.58f,.67f);
    return float3(.94f,.46f,.13f);
}

fragment float4 scenePixel(Vertex v [[stage_in]], constant Camera& c [[buffer(1)]]) {
    float z = c.forward.w/max(v.position.z,1.e-12f);
    if (c.settings.x == 1) {
        float3 edges = v.weights / max(fwidth(v.weights),float3(.000001f));
        float d = min(edges.x,min(edges.y,edges.z));
        bool actor = v.group >= 2 && v.group <= 9;
        float fade = 1.f - .94f*smoothstep(1.5f,6.f,z/c.origin.w);
        float strength = (1.f-smoothstep(.10f,actor ? 1.15f : .72f,d))*fade;
        float3 ink = mix(float3(.025f,.049f,.059f),float3(.063f,.109f,.125f),saturate(v.rgb.r/235.f));
        float3 lines = actor ? mix(labelColor(v.group),float3(.93f,.96f,1.f),.47f) : float3(.28f,.46f,.53f);
        return float4(mix(ink,lines,(actor ? .87f : .58f)*strength),1.f);
    }
    if (c.settings.x == 2) {
        float value = 1.f/(1.f+pow(abs(z/(c.origin.w*1.07f)),2.4f));
        return float4(value,value,value,1.f);
    }
    if (c.settings.x == 3) return float4(labelColor(v.group),1.f);
    float haze = z/(z+c.vertical.w);
    haze = haze*haze*(2.f-haze);
    if (v.group == 0) haze = saturate(1.7f*haze);
    return float4(floor(mix(v.rgb,c.horizon.rgb,haze))/255.f,1.f);
}
