use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();

    // Örnek kullanım: neo new futbol
    if args.len() != 3 || args[1] != "new" {
        eprintln!("Kullanım: neo new <proje_tipi> (örnek: neo new futbol)");
        return;
    }

    let project_type = &args[2];

    match project_type.as_str() {
        "futbol" => create_futbol_project(),
        "haber" => create_haber_project(),
        "ecommerce" => create_ecommerce_project(),
        _ => eprintln!(
            "Bilinmeyen proje tipi: {} (geçerli tipler: futbol, haber, ecommerce)",
            project_type
        ),
    }
}

fn create_futbol_project() {
    let project_name = "neo-futbol-demo";
    let project_path = Path::new(project_name);

    if let Err(e) = fs::create_dir_all(project_path) {
        eprintln!("Klasör oluşturulamadı: {}", e);
        return;
    }

    let readme_content = "# Neo Futbol Demo\n\nBu proje Neo tarafından oluşturulan örnek bir futbol oyunu iskeletidir.\n";
    if let Err(e) = fs::write(project_path.join("README.md"), readme_content) {
        eprintln!("README.md yazılamadı: {}", e);
    }

    if let Err(e) = create_guide(project_path, "futbol") {
        eprintln!("NEO_GUIDE.md yazılamadı: {}", e);
    }

    println!("Proje oluşturuldu: {}", project_name);
}

fn create_haber_project() {
    let project_name = "neo-haber-demo";
    let project_path = Path::new(project_name);

    if let Err(e) = fs::create_dir_all(project_path) {
        eprintln!("Klasör oluşturulamadı: {}", e);
        return;
    }

    let readme_content = "# Neo Haber Demo\n\nBu proje Neo tarafından oluşturulan örnek bir haber uygulaması iskeletidir.\n";
    if let Err(e) = fs::write(project_path.join("README.md"), readme_content) {
        eprintln!("README.md yazılamadı: {}", e);
    }

    if let Err(e) = create_guide(project_path, "haber") {
        eprintln!("NEO_GUIDE.md yazılamadı: {}", e);
    }

    println!("Proje oluşturuldu: {}", project_name);
}

fn create_ecommerce_project() {
    let project_name = "neo-ecommerce-demo";
    let project_path = Path::new(project_name);

    if let Err(e) = fs::create_dir_all(project_path) {
        eprintln!("Klasör oluşturulamadı: {}", e);
        return;
    }

    let readme_content = "# Neo E-Ticaret Demo\n\nBu proje Neo tarafından oluşturulan örnek bir e-ticaret uygulaması iskeletidir.\n";
    if let Err(e) = fs::write(project_path.join("README.md"), readme_content) {
        eprintln!("README.md yazılamadı: {}", e);
    }

    if let Err(e) = create_guide(project_path, "ecommerce") {
        eprintln!("NEO_GUIDE.md yazılamadı: {}", e);
    }

    println!("Proje oluşturuldu: {}", project_name);
}

fn create_guide(project_path: &Path, project_kind: &str) -> std::io::Result<()> {
    let (title, description, tasks) = match project_kind {
        "futbol" => (
            "NEO_GUIDE - Futbol Projesi",
            "Bu proje, basit bir 2D futbol oyunu iskeleti için hazırlanmıştır.",
            "- Top hızını değiştirme\n- Skor sistemini ekleme\n- Kaleci ekleme",
        ),
        "haber" => (
            "NEO_GUIDE - Haber Projesi",
            "Bu proje, basit bir haber listeleme uygulaması iskeleti için hazırlanmıştır.",
            "- Haber kartı tasarımını değiştirme\n- Detay sayfası ekleme\n- Karanlık tema ekleme",
        ),
        "ecommerce" => (
            "NEO_GUIDE - E-Ticaret Projesi",
            "Bu proje, temel bir e-ticaret uygulaması iskeleti için hazırlanmıştır.",
            "- Ürün listesi tasarımını değiştirme\n- Sepet ekranı ekleme\n- Sahte ödeme adımı ekleme",
        ),
        _ => (
            "NEO_GUIDE",
            "Bu proje için açıklama henüz eklenmedi.",
            "- Görevler yakında eklenecek",
        ),
    };

    let guide_content = format!(
        "\
# {title}

{description}

## Kurulum

- İleride buraya Flutter kurulum ve çalıştırma adımları gelecek.

## Dosya Yapısı (yakında)

- Proje dosyaları ve dizinlerin açıklaması burada yer alacak.

## Görevler

{tasks}
"
    );

    fs::write(project_path.join("NEO_GUIDE.md"), guide_content)
}
