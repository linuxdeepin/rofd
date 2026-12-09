use rofd_core::{Document, LoadOptions};
use std::fs;

#[test]
fn repro_386033_ofd_parse() {
    let ofd_path = "/home/deepin/multica_workspaces/v25-0f66ae001f2f/v-10518-509cc0cda999/workdir/rofd/.pms/bugs/386033/20261209_112518521.ofd";
    let bytes = fs::read(ofd_path).expect("failed to read OFD file");
    
    println!("=== Step 1: Document::from_bytes ===");
    let document = match Document::from_bytes(bytes, LoadOptions::default()) {
        Ok(doc) => {
            println!("SUCCESS: document opened, page_count={}", doc.page_count());
            doc
        }
        Err(e) => {
            println!("FAILED: from_bytes error: {:?}", e);
            return;
        }
    };
    
    println!("=== Step 2: document.page(0) ===");
    match document.page(0) {
        Ok(page) => {
            println!("SUCCESS: page(0) loaded, index={}, object_id={}", page.index(), page.object_id());
        }
        Err(e) => {
            println!("FAILED: page(0) error: {:?}", e);
            println!("ERROR TYPE: {}", match &e {
                rofd_core::Error::DuplicateResourceId { object_id, first_kind, duplicate_kind, .. } => 
                    format!("DuplicateResourceId: id={}, first_kind={:?}, duplicate_kind={:?}", object_id, first_kind, duplicate_kind),
                _ => format!("{:?}", e),
            });
        }
    }
}
