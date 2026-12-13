use bootloader_api::info::FrameBufferInfo;

pub mod font;

struct FrameBufferWriter {
    framebuffer: &'static mut [u8],
    info: FrameBufferInfo,
}

impl FrameBufferWriter {
    // TODO
}

fn init() {

}