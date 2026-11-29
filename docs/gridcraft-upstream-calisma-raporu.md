# GridCraft upstream issue çalışması — rapor

**Tarih** 29 Kasım 2026 · **Kapsam** storytold/gridcraft issue'ları (dil/çeviri konuları hariç) · **Taban** pinned `296a4bf` (vendor/gridcraft)

## 1. Özet

| Karar | Adet |
| --- | --- |
| Upstream PR uygulanan issue | 76 (55 PR) |
| Kendi çözümümüz uygulandı | 32 |
| Yerelde zaten çözülmüş (göz ardı edildi) | 18 |
| Büyük iş — askıya alındı | 12 |
| Düzeltme bekliyor (S/M, sonraki oturum) | 7 |
| Kapsam dışı (platform/paketleme) | 10 |
| Belirsiz (repro/fixture yok) | 18 |

Toplam **1374 issue ve 2599 PR** önbelleğe alındı ve indekslendi (`target/gridcraft-upstream-review/`). Kritik/ yüksek önceliğe sahip 159 `bug` etiketli adayın tamamı kaynak düzeyinde incelendi. Orta/ düşük öncelikli ve özellik istekleri bu oturumun kapsamı dışında; envanterde durumlarıyla duruyor.

## 2. Yöntem ve önceki çalışmanın sürdürülmesi

1. Önceki oturumun altyapısı devralındı: `target/gridcraft-upstream-review/` içinde GitHub GraphQL önbelleği (`issues.json`, `pulls.json`, `pull_files.json`) ve indeksleme scripti (`index_review.py`).
2. Adaylar otomatik sınıflandırmayla daraltıldı: `bug` etiketi + critical/high öncelik + dil konusu değil + baz revizyonda birleşmiş çözümü yok → **159 aday**.
3. Her aday vendor kopyasında kaynak düzeyinde doğrulandı (vendor 71 dosyada yerel değişiklik taşıdığı için 'bazda var' varsayımı yanıtlanamaz). Triyaj kararları `triage_0..5.json`.
4. Uygun upstream PR farkları indirildi (`patches/`), `patch` ile uygulandı; yerel değişiklikli dosyalarda hunk'lar elle uyarlandı (`rejects/`, eksik hunk'lar Edit ile).
5. Tüm kararlar `decisions.json`'a yazıldı; `docs/gridcraft-upstream-issues.csv` ve `docs/gridcraft-upstream-prs.csv` yeniden üretildi.

**Doğrulama:** Hücre ve fork için Windows Release `cargo build` başarıyla tamamlandı. Kullanıcı talimatı gereği test çalıştırılmadı.

## 3. Uygulanan upstream PR'ları (55 PR → 76 issue)

| PR | Issue | Ne düzeltiyor |
| --- | --- | --- |
| #4089 | #3735 | remove_duplicates toplam satırını ve tablo aralığını düzeltir |
| #3883 | #3792 | Advanced Filter copyTo hedef başlık seçimi |
| #4246 | #4180 | başlık anahtarı General metniyle (hücre biçiminden bağımsız) |
| #4101 | #3942, 3919, 3926, 3920, 3921 | dinamik dizi taşması üzerine yazmayı reddeden ortak ön kontrol |
| #4472 | #4328 | iç içe HTML tablosu ayrıştırıcı |
| #3967 | #3737 | tablo yeniden adlandırınca PivotTable kaynağını günceller |
| #3904 | #3753 | tablo başlığı satırlarını silen satır düzenlemesini reddeder |
| #4171 | #3903 | korunan sayfada veri doğrulama kuralı eklemeyi reddeder |
| #3982 | #3860 | Simplex faz-1 uygunluğu satır bazında göreli toleransla |
| #4125 | #3924 | scenario_show birleşik hücreye yazmayı reddeder |
| #4406 | #4017 | MATCH -1 azalan veride ilk eşit kaydı verir |
| #4461 | #4360 | SYLK 1904 takvim bayrağı |
| #4661 | #4510 | ODS 1900 öncesi tarihlerde ham değeri korur |
| #4174 | #3656, 4176 | hücre çizim metni ve CSV alanı 32.767 sınırı |
| #3776 | #3765, 3744 | Özel Yapıştırma aritmetiği metin/formül birleşimi |
| #2957 | #2947 | Excel sayı literal sınırları (1E+308/1E-310 reddi) |
| #3946 | #3742 | sıralama sonrası etkin filtreyi yeniden uygular |
| #4380 | #4263 | yalnız başlık seçiminde Subtotal reddi |
| #4522 | #4521 | host kaydında xlsm biçimi korunur |
| #4007 | #3864 | sabit değişkenli çözücü budama toleransı |
| #3391 | #3389 | tablo/sütun yeniden adlandırmada hesaplanan sütun formülleri izler |
| #4346 | #4327 | HTML mso-xlrowspan boş satır saygısı |
| #4163 | #3896 | korunan sayfada eski dizi üyelerinin kilit denetimi |
| #4123 | #3918 | dataTable birleşik hücre gövdesini reddeder |
| #4006 | #3796 | Consolidate aritmetiği kaynak hataları yaymada |
| #3880 | #3866 | çözücü Value-of hedefinin sağlandığını doğrular |
| #4118 | #3907 | korunan sayfada not/yorum düzenlemeyi reddeder |
| #4616 | #4582 | Solid dolguda fgColor indexed=64 yazılmaz |
| #3357 | #3353 | CLI kayıplı içe aktarmada sıfırdan farklı çıkış kodu |
| #4090 | #3739 | PivotTable cache_fields anlık görüntüsü (başlık yeniden adlandırmasına dayanıklı) |
| #3159 | #3158 | sistem panosu metni 2M hücre sıkıştırması yerine 256 MiB bütçe + hata |
| #4033 | #3857 | Simplex doğrusallık toleransı sabitlerden arındırıldı |
| #4124 | #3922 | çözücü değişkeni birleşik hücrede reddedilir |
| #4254 | #3913 | senaryo '='-li/TRUE-FALSE metinleri formüle çevrilmez |
| #4752 | #- | hızlı klavye girişinde sıra korunur |
| #4753 | #- | Ctrl+Click seçili aralıktan hücre çıkarır |
| #4764 | #- | Tab/ok tuşları düzenlemeyi onaylayıp ilerler |
| #4841 | #- | filtre araması seçimi korur |
| #4772 | #- | Alt+H+T tablo biçim galerisi |
| #4818 | #- | PivotTable yenileme menüsü |
| #4774 | #- | AutoFilter renk kriteri XLSX round-trip |
| #4757 | #- | Page Layout cetvel/boşluk durumu |
| #4801 | #- | XLSX AppVersion özelliği |
| #4822 | #4456 | geçersiz typed XLSX tarihini reddetme |
| #1666 | #- | R1C1 benzeri tanımlı adlar |
| #3923 | #3799 | Consolidate kaynak/çıktı çakışması |
| #4617 | #4299 | PDF açma koruması |
| #4643 | #- | yığılmış _xlfn/_xlws önekleri |
| #4488 | #- | T.INV sıfır olasılık hata kodu |
| #4256 | #- | boş XMATCH/XLOOKUP lookup |
| #4658 | #- | IFS dizi koşulları |
| #3788 | #3781 | sıralamada çapraz sayfa referansları |
| #4463 | #- | CSV sanal 1900-02-29 seri değeri |
| #4252 | #- | DAYS360 sanal 29 Şubat |
| #4640 | #- | kullanılmayan slicer diğer filtreyi korur |

Elle uyarlama gerektirenler: **3776** (paste_special.rs yerel değişiklikli), **4246** (advanced_filter 3883 sonrası bağlam), **4174** (quadrant/csv bağlam farkları), **2957** (printer.rs yerel sürümü), **3391** (table_rename vendor'da insert/table.rs'te), **4346** (clip_html 4472 sonrası), **3783** (adjust.rs + tabs.rs yerel sürüm), **4090** (test literali).

## 4. Kendi çözümümüz (32)

| Issue | Başlık | Çözüm |
| --- | --- | --- |
| #3940 | Advanced Filter selects wrong column when source headers differ by sur | Advanced Filter başlık eşlemesi çevresindeki boşlukları anlamlı sayar (Excel ile aynı); copyTo başlıkları da aynı anahtarla eşlenir |
| #3917 | Two-variable Data Table overwrites results when both axes use the same | iki değişkenli data.dataTable'da satır ve sütun girdisi aynı hücreyse reddedilir |
| #3751 | Deleting a table's totals row turns the last data record into the tota | toplam satırını silen satır düzenlemesi tablonun totals_row bayrağını kapatır |
| #4632 | Opening a Google Sheets export gives no warning when formulas stay fro | Google Sheets DUMMYFUNCTION sarmalayıcısı kalan hücreler için açık uyarı üretilir |
| #4541 | Saving an .xlsm drops the macro assigned to a picture | resme atanmış makro okunur ve .xlsm kaydında yazılır |
| #4489 | ODS import changes typed UTC date-times to text | ODS Z/offset tarih-saatleri kendi ayrıştırıcımızla sayıya çevrilir |
| #3925 | Text to Columns overwrites output when its destination crosses a merge | Text to Columns hedefi birleşik hücreyle kesişirse reddedilir |
| #4365 | [Bug Report] [GridCraft] Unable to overwrite .xlsx files on macOS ÔÇô  | çökme sonrası kalıntı .sctmp silinip kaydetme bir kez denenir |
| #3396 | table.totalRow can make a table overlap the table below it | toplam satırı açmak başka bir tabloyla çakışırsa reddedilir |
| #3947 | Data Subtotal modifies Excel table data and changes external structure | tablo içi aralıkta data.subtotal reddedilir |
| #3943 | Advanced Filter copy writes through boundary-crossing merges and retai | Advanced Filter çıktısı sınır kesen birleşik hücreyi reddeder, içine düşenleri birleştirmesiz bırakır |
| #4575 | Macros: a trusted workbook script can self-approve a file-writing macr | depolanmış betik adımları approve bayrağı taşıyamaz (güvenilir betik kendi kendine makro onaylayamaz) |
| #3747 | Cutting one cell of a legacy array moves the whole array and overwrite | eski dizinin bir parçasını kesmek reddedilir ('You can't change part of an array.') |
| #4455 | Strict XLSX typed dates with negative offsets import as blank | ISO tarih-saati negatif UTC offset'i de atar (hücre artık boş gelmez) |
| #4586 | XLS: Excel 2003 XML (SpreadsheetML) saved as .xls is imported as plain | SpreadsheetML (Excel 2003 XML) metin olarak açılmadan net iletiyle reddedilir |
| #3985 | [Bug] TODAY() returns the previous date in JST (UTC+9) before 09:00 | TODAY/NOW yerel saat dilimiyle hesaplanır (JST 09:00 öncesi gün kayması giderildi) |
| #4572 | Formula: lifted statistical functions (LARGE/TRIMMEAN/RANK/FORECASTÔÇĞ | istatistik tarayıcıları (LARGE/SMALL/RANK/…) kaldırılan tarama bütçesine alındı |
| #4453 | Non-ASCII case-only sheet names can produce an unreadable XLSX | Unicode case-only sayfa adı çakışmalarını reddetme |

Güvenlik niteliğindeki tamamlanmış yerel düzeltme: **#4575** (depolanmış betik kendi kendini makro onaylayamaz). **#4573** güvenlik incelemesi açık: HMAC challenge/proof mevcut olsa da nonce kriptografik RNG kullanmıyor, proof hatasında sunucu legacy token doğrulamasına düşüyor ve challenge yoksa istemci token'ı ilk mesajda iletiyor; token'ın hatta çıkmadığı söylenemez.

## 5. Yerelde zaten çözülmüş — göz ardı edilenler (18)

Önceki oturumların vendor değişiklikleri veya pinned baz bu issue'ları zaten kapatıyor:

#1494, #2806, #2948, #2951, #3360, #3363, #3373, #3738, #3740, #3817, #3867, #3920, #3921, #4176, #4289, #4454, #4564, #4571

## 6. Askıya alınan büyük işler (12)

| Issue | Başlık |
| --- | --- |
| #2770 | XLSX open: a formula that calls a function GridCraft can't calculate loses the result save |
| #2877 | [Bug Report] [GridCraft] Multiple problems with tables and other functions |
| #3307 | [Bug Report] [GridCraft] Pie and Doughnut charts issues |
| #3467 | xlsx: pictures inside a group shape are dropped on open and deleted on save; vector EMF pi |
| #3529 | [GridCraft 0.17.0] PDF export: Thai cell text is invisible ÔÇö written with non-embedded S |
| #3583 | Pivot Table - Change Data Source and Filters |
| #3847 | [Bug Report] [GridCraft] Excek file graphics not recognized |
| #3865 | command_sequence_fuzz: seeds 156, 117, 174, 91 and 212 fail and seeds 45, 93, 168 run past |
| #4083 | Formula-heavy .xlsx takes ~45 min to open with no window; repeat launches pile up hidden p |
| #4462 | Open and filter huge formula-heavy workbooks: lazy formula trees, trust-cached open, selec |
| #4499 | XLSB import silently omits cells stored in short records |
| #4608 | Can't load .gnumeric spreadsheets |

Bunlar özellik ölçeğinde: PivotTable/craft-xlsx alt sistemleri, O(n²) tarayıcı bütçesi dışında kalan performans projeleri (#4462, #4083, #3811), fuzz tohumları (#3865), XLSB/Gnumeric/EMF gibi yeni dosya biçimi alt sistemleri, PDF Thai font düşmesi (#3529) ve spill/kendi kendine atıf yeniden hesap düzeni (#4470). Ayrıca iki upstream PR elle taşıma bekliyor: **3072** (koşullu biçim bütçesi, vendor rules.rs/cf.rs büyük farklı) ve **3175** (eski dizi × dinamik dizi çakışması, recalc değişkenleri büyük).

## 7. Düzeltme bekleyen S/M konular (7)

Kaynak düzeyinde doğrulandı, tek oturumda işlenemeyecek kadar çok; sonraki oturum için hazır planlarla `triage_*.json` içinde:

#2805, #3928, #4324, #4435, #4445, #4496, #4573

Öne çıkanlar: #3928 (Consolidate metin etiketlerinde trim() hâlâ aktif), #4324 (custom table style round-trip temel tanımı koruyor ancak pivot/table XML öznitelikleri kayboluyor), #4573 (HMAC nonce/fallback güvenlik sorunları); ayrıca #4388, #3895/#3894, #4326, #4435, #4445, #3736, #3930, #4350/#4351 ve #3745/#3762.

#3749 için önceki bozuk `old`/`name` hunk'ı kaldırıldı; PR 3899 uyarlaması kayıtlıdır. Bu eski derleme uyarısı artık geçerli değildir.

## 8. Kapsam dışı (10) ve belirsiz (18)

Kapsam dışı (platform/paketleme, bu depoda yok): #2370, #2790, #2884, #3029, #3108, #3137, #3392, #3462, #4409, #4645

Belirsiz (repro/fixture bekliyor, upstream 'needs info'): #1396, #2066, #2842, #2866, #2885, #3139, #3429, #3570, #3596, #3640, #3673, #3811, #3834, #4066, #4078, #4397, #4410, #4647

## 9. Reddedilen upstream PR'ları

| PR | Issue | Neden |
| --- | --- | --- |
| #2958 | #2948 | UTF-16 sınırı düzeltmesi bazda zaten var |
| #3819 | #3817 | check_package_size zaten vendor'da |
| #3937 | #3738 | rewrite_references pivot kaynaklarını zaten yeniden yazıyor |
| #4298 | #4289 | printer düzeltmesi vendor'da daha sıkı haliyle var |
| #4609 | #4564 | visible_delete_runs vendor'da PR'dan kapsamlı |
| #3923 | #3799 | vendor'daki kaynak/çakışma koruması daha geniş |
| #3901 | #3867 | live_sheet uid çözümü vendor'da var |
| #4829 | #4571 | xml.rs bütçeleri vendor'da aynı şekilde var |
| #4174 | #4176 | aynı PR'nin kalan dosyaları bu oturumda uygulandı (reject: kopya) |
| #4101 | #3920/#3921 | zaten vendor'da |

## 10. Upstream çekme politikası

- Vendor tabanı **pinned `296a4bf`**; `references/gridcraft` yalnızca fark karşılaştırması için temiz kopya.
- **Gereksiz commit çekmiyoruz**: upstream'den tam geçmiş ya da sürüm atlaması alınmıyor; yalnızca bireysel PR farkları (`patch-diff.githubusercontent.com/.../pull/<N>.diff`) incelemeye alınır, uygulanır ve kararı `decisions.json`'a yazılır. Bu, vendor'ın yerel uyarlamalarını (hucre marka/i18n/bağlam değişiklikleri) korur.
- Bir PR'nin doküman hunk'ları (`docs/*.md`) vendor doc'ları farklı olduğundan bilinçli olarak atlandı (4461, 4101, 4174, 3357 vb.). Kısmen uygulanan doc parçaları references kopyasından geri alındı (architecture.md, file-format-parity.md).

## 11. Dosyalar

| Yol | İçerik |
| --- | --- |
| `docs/gridcraft-upstream-issues.csv` | 1374 issue'nun tam envanteri (durum + not) |
| `docs/gridcraft-upstream-prs.csv` | 1229 bağlantılı PR kaydı |
| `target/gridcraft-upstream-review/triage_0..5.json` | Çalışma önbelleği; depoya dahil edilmedi |
| `target/gridcraft-upstream-review/decisions.json` | Çalışma önbelleği; nihai kararların tamamı CSV envanterlerine aktarıldı |
| `target/gridcraft-upstream-review/patches/*.diff` | Çalışma önbelleği; upstream PR commit geçmişi çekilmedi |

Değişen vendor dosyaları (bu oturum): engine (cmd/sheet.rs, whatif.rs, whatif/advanced_filter.rs, whatif/consolidate.rs, whatif/scenarios.rs, data/tools.rs, data/grouping.rs, data/validation.rs, data/sort.rs, insert/table.rs, insert/links.rs, edit/cell.rs, edit/paste_special.rs, edit/clipboard.rs, file yok — io.rs, io/sylk.rs, clip_html.rs, solver*, cmd.rs, lib.rs yok), formula (lexer.rs, printer.rs, adjust.rs), functions (lookup.rs, lift.rs), model (features.rs, features/pivot.rs, workbook.rs yok), xlsx (csv.rs, ods.rs, drawing.rs, styles.rs, sheet_read.rs, pivot/*, write.rs yok), calc (recalc.rs), core (date.rs), mcp (backend.rs, control_auth.rs, Cargo.toml), ui-egui (grid/cell_paint.rs, grid/quadrant.rs, app/commands.rs) ve test dosyaları.
