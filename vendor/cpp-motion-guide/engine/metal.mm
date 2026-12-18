// Off-screen Metal renderer for the existing C++ scene interface.
// Compile this translation unit with ARC and link Metal, CoreGraphics and Foundation.
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <Metal/Metal.h>

#include "api.hpp"
#include <array>
#include <cstdio>
#include <cstring>
#include <stdexcept>
#include <string>
#include <vector>

namespace {
constexpr NSUInteger width = 1920, height = 1080;
constexpr NSUInteger rowBytes = width * 4, frameBytes = rowBytes * height;
constexpr int ringSize = 3;
constexpr auto colorFormat = MTLPixelFormatRGBA8Unorm;
constexpr auto depthFormat = MTLPixelFormatDepth32Float;

struct MetalError : std::runtime_error {
    using std::runtime_error::runtime_error;
};
void require(bool ok, const char* message, NSError* error = nil) {
    if (ok) return;
    std::string detail = message;
    if (error) detail += std::string(": ") + error.localizedDescription.UTF8String;
    throw MetalError(detail);
}

struct Slot {
    id<MTLBuffer> triangles = nil;
    id<MTLBuffer> readback = nil;
    id<MTLCommandBuffer> pending = nil;
};

class Renderer {
    id<MTLDevice> device = nil;
    id<MTLCommandQueue> queue = nil;
    id<MTLRenderPipelineState> background = nil, surface = nil;
    id<MTLDepthStencilState> depthTest = nil;
    id<MTLTexture> color = nil, depth = nil;
    std::array<Slot,ringSize> slots;
    std::vector<unsigned char> rgb = std::vector<unsigned char>(width * height * 3);

    id<MTLRenderPipelineState> pipeline(id<MTLLibrary> library, NSString* vertex, NSString* fragment) {
        auto desc = [MTLRenderPipelineDescriptor new];
        desc.vertexFunction = [library newFunctionWithName:vertex];
        desc.fragmentFunction = [library newFunctionWithName:fragment];
        require(desc.vertexFunction && desc.fragmentFunction, "Missing Metal shader function");
        desc.colorAttachments[0].pixelFormat = colorFormat;
        desc.depthAttachmentPixelFormat = depthFormat;
        NSError* error = nil;
        auto state = [device newRenderPipelineStateWithDescriptor:desc error:&error];
        require(state != nil, "Could not create the rendering pipeline", error);
        return state;
    }

    id<MTLTexture> target(MTLPixelFormat format) {
        auto desc = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:format
                     width:width height:height mipmapped:NO];
        desc.usage = MTLTextureUsageRenderTarget;
        desc.storageMode = MTLStorageModePrivate;
        auto texture = [device newTextureWithDescriptor:desc];
        require(texture != nil, "Could not allocate the render target");
        return texture;
    }

    void submit(Slot& slot, Constants c, const Triangle* triangles, int size) {
        const NSUInteger bytes = sizeof(Triangle) * NSUInteger(size);
        if (bytes) {
            if (slot.triangles.length < bytes) {
                slot.triangles = [device newBufferWithLength:bytes options:MTLResourceStorageModeShared];
                require(slot.triangles != nil, "Could not allocate the triangle buffer");
            }
            std::memcpy(slot.triangles.contents, triangles, bytes);
        }

        auto command = [queue commandBuffer];
        require(command != nil, "No Metal command buffer");
        auto pass = [MTLRenderPassDescriptor renderPassDescriptor];
        pass.colorAttachments[0].texture = color;
        pass.colorAttachments[0].loadAction = MTLLoadActionDontCare;
        pass.colorAttachments[0].storeAction = MTLStoreActionStore;
        pass.depthAttachment.texture = depth;
        pass.depthAttachment.clearDepth = 0.0;
        pass.depthAttachment.loadAction = MTLLoadActionClear;
        pass.depthAttachment.storeAction = MTLStoreActionDontCare;

        auto draw = [command renderCommandEncoderWithDescriptor:pass];
        require(draw != nil, "No Metal render encoder");
        [draw setRenderPipelineState:background];
        [draw setFragmentBytes:&c length:sizeof(c) atIndex:1];
        [draw drawPrimitives:MTLPrimitiveTypeTriangle vertexStart:0 vertexCount:3];
        if (bytes) {
            [draw setRenderPipelineState:surface];
            [draw setDepthStencilState:depthTest];
            [draw setCullMode:MTLCullModeNone];
            [draw setVertexBuffer:slot.triangles offset:0 atIndex:0];
            const NSUInteger vertices = NSUInteger(size)*3;
            if (c.sun.w > 0 && c.layer == 0) {
                c.shadow = 1;
                [draw setVertexBytes:&c length:sizeof(c) atIndex:1];
                [draw drawPrimitives:MTLPrimitiveTypeTriangle vertexStart:0 vertexCount:vertices];
                c.shadow = 0;
            }
            [draw setVertexBytes:&c length:sizeof(c) atIndex:1];
            [draw drawPrimitives:MTLPrimitiveTypeTriangle vertexStart:0 vertexCount:vertices];
        }
        [draw endEncoding];

        // Keep render targets private. Only the completed image crosses to host memory.
        auto copy = [command blitCommandEncoder];
        require(copy != nil, "No Metal readback encoder");
        [copy copyFromTexture:color sourceSlice:0 sourceLevel:0
                 sourceOrigin:MTLOriginMake(0,0,0) sourceSize:MTLSizeMake(width,height,1)
                     toBuffer:slot.readback destinationOffset:0
       destinationBytesPerRow:rowBytes destinationBytesPerImage:frameBytes];
        [copy endEncoding];
        slot.pending = command;
        [command commit];
    }

    void emit(Slot& slot) {
        [slot.pending waitUntilCompleted];
        require(slot.pending.status == MTLCommandBufferStatusCompleted,
                "Metal command failed", slot.pending.error);
        const auto* rgba = static_cast<const unsigned char*>(slot.readback.contents);
        for (NSUInteger i=0;i<width*height;++i) {
            rgb[3*i]   = rgba[4*i];
            rgb[3*i+1] = rgba[4*i+1];
            rgb[3*i+2] = rgba[4*i+2];
        }
        slot.pending = nil;
        if (std::fwrite(rgb.data(),1,rgb.size(),stdout) != rgb.size())
            throw std::runtime_error("Could not pipe frame to FFmpeg");
    }

public:
    Renderer() {
        device = MTLCreateSystemDefaultDevice() ?: MTLCopyAllDevices().firstObject;
        require(device != nil, "No Metal device");
        queue = [device newCommandQueue];
        require(queue != nil, "No Metal command queue");

        // Compile through Metal.framework. The optional offline Xcode shader tools
        // are not required on the viewer's Mac.
        NSError* error = nil;
        auto source = [NSString stringWithContentsOfFile:@"preview.metal"
                       encoding:NSUTF8StringEncoding error:&error];
        require(source != nil, "Cannot read preview.metal", error);
        auto library = [device newLibraryWithSource:source options:nil error:&error];
        require(library != nil, "Shader compilation failed", error);
        background = pipeline(library, @"backgroundVertex", @"backgroundPixel");
        surface = pipeline(library, @"sceneVertex", @"scenePixel");
        color = target(colorFormat);
        depth = target(depthFormat);
        auto desc = [MTLDepthStencilDescriptor new];
        desc.depthCompareFunction = MTLCompareFunctionGreater;
        desc.depthWriteEnabled = YES;
        depthTest = [device newDepthStencilStateWithDescriptor:desc];
        require(depthTest != nil, "Cannot configure depth testing");
        for (auto& slot : slots) {
            slot.readback = [device newBufferWithLength:frameBytes options:MTLResourceStorageModeShared];
            require(slot.readback != nil, "Could not allocate a readback buffer");
        }
        std::fprintf(stderr,"Hardware adapter: Metal / %s\n",device.name.UTF8String);
    }

    void render(int count, Sample sample) {
        // Keep three frames in flight. Reuse an upload buffer only after its GPU
        // work has completed, and drain every shot in order (even a single frame).
        for (int i=0;i<count;++i) {
            @autoreleasepool {
                auto& slot = slots[i%ringSize];
                if (slot.pending) emit(slot);
                Constants c{};
                const Triangle* data = nullptr;
                int n = sample(i,&c,&data);
                if (n < 0 || (n && !data)) throw std::runtime_error("Scene sampling failed");
                submit(slot,c,data,n);
            }
        }
        for (int i=(count>ringSize ? count-ringSize : 0);i<count;++i)
            emit(slots[i%ringSize]);
        if (std::fflush(stdout)) throw std::runtime_error("FFmpeg input closed");
    }
};
} // namespace

extern "C" GUIDE_LINK int renderGuide(int count, Sample sample) {
    @autoreleasepool {
        try {
            Renderer renderer;
            renderer.render(count,sample);
            return 0;
        } catch (const MetalError& e) {
            std::fprintf(stderr,"Metal unavailable: %s\n",e.what());
            return 2;
        } catch (const std::exception& e) {
            std::fprintf(stderr,"%s\n",e.what());
            return 1;
        }
    }
}
