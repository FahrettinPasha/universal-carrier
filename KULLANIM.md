# Kullanım (Türkçe)

Motorun iç adı `motor_rs`, komut da bu adla çalışır.

Sahne tarifleri `kanal/motor/cekimler/*.js` içinde kalır, hiçbiri değişmez. Köprü (`kopru/kayit.js`) planı başsız tarayıcıda kurar, sahneyi ve her alt karenin değişimini Rust'a akıtır; çizimi ekran kartında bu motor yapar.
Ara dosyalar `~/.cache/motor_rs/`. Derleme: `cargo build --release --offline` (sürümler `Cargo.lock` içinde kilitli).

## Kullanım
| İş | Komut |
|---|---|
| Tek kare | `motor_rs pamuk:dagUst --kare 48,60 --cik <klasör>` |
| Bütün film | `motor_rs film <liste.txt> --hedef <klasör>` (satır: `pamuk:dagUst`; durdurmak için `touch <klasör>/DUR`) |
| Yalnız değişeni çek | aynı komutu aynı klasöre yeniden ver: girdisi değişmeyen saniyeler çizilmez |
| Canlı önizleme | `motor_rs pamuk:dagUst --canli` → `http://127.0.0.1:8787/rs/canli.html` (yalnız bu bilgisayar) |
| Hileleri sına | `motor_rs film <liste.txt> --hedef <klasör> --sina`: 3 kareyi hilesiz de çizer, sınırı aşan hileyi o planda gevşetir ya da kapatır (`hile/<plan>.json`), sonraki çekim bunu kullanır |
| Hile haritası | `--harita`: yeşil gökyüzü, sarı önbellek, kırmızı gerçek |
| Kalite kipi | `--kalite` (tek kare ve film): havadan planda zemine gerçek taş ve geven, hızlı planda 24 alt kare. Daha yavaş |
| Kurguya ver | çekim klasörünü `kurgu.py`'ye göster: `KLIP=<motor klasörüne göre yol> python3 kurgu.py …`; motor `.kam.json` ses verisini de yazar |
| Hilesiz çekim | `--desen 0 --dumansiz` |
| Assembly ölçümü | `motor_rs asmolc`; kapatmak için `ASMSIZ=1` |

Çekim başında kod `<klasör>/kod` içine dondurulur: film sürerken tarif değişse de yarısı farklı çıkmaz.

## Hileler
- **Pişmiş gölge:** güneş plan boyunca sabit; duran her şeyin gölgesi bir kez hesaplanır, kare başına yalnız oyuncu ve araç.
- **Bir kez boya:** yüzey ışığı film karesi başına 3 kez hesaplanır (`--desen 3`), öteki alt kareler okur. Kenar yumuşatma ve hareket yine 12 alt karedir. Namlu ışığı değişince önbellek yenilenir.
- **Yalnız görünen set:** kamera ve gölgenin görmediği örnek, küme ve üçgen çizilmez.
- **Pişmiş duman ışığı:** dumanın iri şekli ve iç ışığı film karesi başına bir kez.
- **Kalabalık** (`kopru/kalabalik.js`): 4 asker gerçek yürüyüş kaydından bir adım döngüsü kaydeder, yüzlercesi farklı yer, boy ve fazda oynatır. Faz yoldan hesaplanır, ayak kaymaz; gövde yokuşa oturur. 15 m'den yakına konmaz. Örnek plan: `rs/deneme:tabur`.
- Yakındaki asker, silah, araç ve el her zaman gerçek çizilir.

## Lisans atfı
- Yüzey ışığı ve gölge kodunun bir bölümü three.js'ten uyarlanmıştır: MIT License, Copyright © 2010-2026 three.js authors. Tam metin: `THIRD_PARTY.md`.
- `ash` 0.38 (MIT / Apache-2.0), `libloading` 0.8 (ISC). Öteki Rust paketleri MIT / Apache-2.0.

## Denenip atılanlar
- Yakın yere 5 kat sık çim: yan yana fark seçilmedi, kayalık yamacı ezdi, karda tarlaya döndü.
- Set deposu: sıradaki planlar arkada kurulduğu için açılış süresi zaten bekletmiyor.
- Hacimli ışık, 1. deneme (`--huzme <kararma>,<toz>`, kapalı): 6 planda belirgin iyi değil; toz payı güneşe karşı planı soldurdu.

## Dayanıklılık ve hata avı
- Film kipi sıradaki planı ancak ekran belleği yetiyorsa açar; düşen planı bir kez daha dener ve bunu özetinde söyler.
- Doku deposu `~/.cache/motor_rs/doku/`: 4 MB üstü dokular içeriğinin iziyle saklanır, silinirse kendiliğinden yeniden kurulur.
- `KAYDET=<dosya>` planın bütün paketini saklar, `--oynat <dosya>` tarayıcısız yeniden çeker. `KIRLET=1` boş belleği bilinen sayıyla doldurur. `motor_rs tut <MB>` ekran belleğini daraltır.
- Ekran kartı düşerse `ARIZA:` satırı hatalı adresi ve en yakın tamponu yazar.
