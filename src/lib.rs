use wasm_bindgen::prelude::*;

// ImageNet normalization constants
const IMAGENET_MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const IMAGENET_STD: [f32; 3] = [0.229, 0.224, 0.225];

// Utility function for preprocessing images
#[wasm_bindgen]
pub fn preprocess_image(image_data: Vec<u8>, width: u32, height: u32) -> Vec<f32> {
    let mut processed = Vec::with_capacity((3 * 224 * 224) as usize);
    
    // Simple resize to 224x224 and normalize
    for c in 0..3 {
        for y in 0..224 {
            for x in 0..224 {
                // Simple nearest neighbor sampling
                let src_x = (x * width / 224) as usize;
                let src_y = (y * height / 224) as usize;
                let src_idx = (src_y * width as usize + src_x) * 4 + c; // RGBA
                
                if src_idx < image_data.len() {
                    let pixel = image_data[src_idx] as f32 / 255.0;
                    let normalized = (pixel - IMAGENET_MEAN[c]) / IMAGENET_STD[c];
                    processed.push(normalized);
                } else {
                    processed.push(0.0);
                }
            }
        }
    }
    
    processed
}

// Simple function for testing
#[wasm_bindgen]
pub fn create_random_input() -> Vec<f32> {
    // Generate random normalized input for testing
    (0..(3 * 224 * 224))
        .map(|i| {
            let c = i / (224 * 224);
            let val = (js_sys::Math::random() as f32 - 0.5) * 2.0; // Random [-1, 1]
            (val - IMAGENET_MEAN[c % 3]) / IMAGENET_STD[c % 3]
        })
        .collect()
}

