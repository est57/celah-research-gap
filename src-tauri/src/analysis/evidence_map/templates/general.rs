//! Any field, from law and literature to agriculture and physics.

use super::{AxisDef, PLACE};

pub const AXES: [AxisDef; 4] = [
    AxisDef { id: "Metode penelitian", en: "Research method", rows: &[
        ("Eksperimen", "Experiment", "experiment*|laboratory test*|field trial*|randomized|randomised|quasi experiment*|eksperimen*|percobaan|rancangan acak|uji laboratorium"),
        ("Survei dan kuesioner", "Survey and questionnaire", "survey*|questionnaire*|respondents|survei|kuesioner|angket|responden"),
        ("Wawancara dan observasi", "Interviews and observation", "interview*|focus group*|ethnograph*|participant observation|qualitative|phenomenolog*|wawancara|kualitatif|etnografi|fenomenologi"),
        ("Studi kasus", "Case study", "case study|case studies|studi kasus"),
        ("Tinjauan pustaka", "Literature review", "literature review|systematic review|scoping review|meta analys*|bibliometric*|review of the literature|this review|tinjauan pustaka|kajian pustaka|studi literatur|studi pustaka|tinjauan sistematis"),
        ("Analisis teks dan dokumen", "Text and document analysis", "content analysis|discourse analysis|textual analysis|document analysis|hermeneutic*|close reading|semiotic*|literary analysis|literary criticism|narratolog*|postcolonial*|psychoanaly*|intertextual*|kritik sastra|sosiologi sastra|analisis isi|analisis wacana|analisis teks|semiotika|hermeneutika"),
        ("Kajian hukum", "Legal analysis", "doctrinal|statute approach|statutory|case law|comparative law|legal analysis|legal research|yuridis*|hukum normatif|pendekatan perundang undangan"),
        ("Kajian sejarah dan arsip", "Historical and archival study", "archival|archives|historical analysis|historiograph*|primary sources|oral history|arsip|metode sejarah|sejarah lisan"),
        ("Pemodelan dan simulasi", "Modelling and simulation", "simulation*|mathematical model*|numerical model*|computational model*|finite element|simulasi|pemodelan|model matematika"),
        ("Pembelajaran mesin", "Machine learning", "machine learning|deep learning|reinforcement learning|federated learning|neural network*|random forest|support vector|pembelajaran mesin|jaringan saraf"),
        ("Analisis data sekunder", "Secondary data analysis", "secondary data|panel data|time series|regression|econometric*|census data|data sekunder|data panel|regresi|deret waktu"),
        ("Penelitian pengembangan", "Design and development", "research and development|design based research|design science|action research|prototype*|addie|penelitian pengembangan|penelitian tindakan|purwarupa|prototipe"),
    ] },
    AxisDef { id: "Objek penelitian", en: "Research subject", rows: &[
        ("Individu dan masyarakat", "People and communities", "participants|respondents|community|communities|individuals|households|women|men|people|masyarakat|responden|informan|individu|rumah tangga|perempuan"),
        ("Pelajar dan pengajar", "Learners and teachers", "student*|teacher*|lecturers|learners|pupils|siswa|mahasiswa|guru|dosen|peserta didik"),
        ("Pasien dan tenaga kesehatan", "Patients and health workers", "patient*|nurses|physicians|health workers|healthcare workers|pasien|perawat|tenaga kesehatan"),
        ("Perusahaan dan organisasi", "Companies and organisations", "firm|firms|company|companies|enterprises|smes|organization*|organisation*|employees|perusahaan|umkm|organisasi|karyawan"),
        ("Pemerintah dan kebijakan", "Government and policy", "government*|public policy|policy makers|policymak*|policy implementation|policy analysis|education policy|health policy|economic policy|public sector|regulations|regulatory framework|legislation|pemerintah*|kebijakan|peraturan|undang undang"),
        ("Teks, karya, dan media", "Texts, works and media", "novels|novelist*|fiction|poem*|poetry|literary|film|films|newspaper*|social media|manuscript*|corpus|naskah|puisi|cerpen|karya sastra|media sosial|surat kabar"),
        ("Sistem dan perangkat", "Systems and devices", "software|sensor|sensors|device|devices|algorithm*|information system*|robot*|perangkat lunak|aplikasi berbasis|aplikasi mobile|sistem informasi|perangkat"),
        ("Bahan dan zat", "Materials and substances", "raw material*|materials science|composite*|compound|compounds|polymer*|alloy*|concrete|nanoparticle*|bahan|senyawa|beton|polimer"),
        ("Tumbuhan, hewan, dan mikroba", "Plants, animals and microbes", "plant|plants|crop|crops|cattle|mice|rats|fish|bacteria*|fungi|species|tanaman|hewan|ternak|ikan|bakteri|tikus|jamur"),
        ("Lingkungan dan wilayah", "Environment and areas", "soil|water quality|forest*|climate|ecosystem*|urban|rural|river*|lingkungan|hutan|tanah|iklim|perkotaan|pedesaan|sungai|kawasan"),
    ] },
    PLACE,
    AxisDef { id: "Fokus hasil", en: "Outcome focus", rows: &[
        ("Efektivitas dan kinerja", "Effectiveness and performance", "effectiveness|efficacy|performance|accuracy|efficiency|efektivitas|kinerja|akurasi|efisiensi"),
        ("Faktor dan pengaruh", "Factors and influence", "factors|determinants|predictors|influence|influences|associated with|effect of|effects of|faktor|pengaruh|determinan|hubungan antara"),
        ("Persepsi dan pengalaman", "Perceptions and experience", "perception*|attitude*|experience|experiences|satisfaction|acceptance|persepsi|sikap|pengalaman|kepuasan|penerimaan"),
        ("Biaya dan ekonomi", "Cost and economics", "cost|costs|economic|profit*|income|price|prices|biaya|ekonomi|pendapatan|laba|harga"),
        ("Risiko dan keamanan", "Risk and safety", "risk|risks|safety|security|hazard*|vulnerabilit*|risiko|keamanan|keselamatan|bahaya"),
        ("Rancangan dan pengembangan", "Design and development", "we propose|is proposed|novel method|framework|new design|developed a|rancang bangun|perancangan|pengembangan|kerangka kerja"),
        ("Makna dan penafsiran", "Meaning and interpretation", "meaning|meanings|narrative*|cultural representation*|cultural identity|national identity|social identity|symbolism|hermeneutic*|makna|penafsiran|representasi|narasi|identitas|simbol*"),
        ("Perubahan dari waktu ke waktu", "Change over time", "trends in|historical trends|history of|historical|over time|longitudinal|perkembangan|sejarah|tren|dari waktu ke waktu"),
        ("Keberlanjutan dan dampak", "Sustainability and impact", "sustainab*|environmental impact|social impact|emission*|resilience|keberlanjutan|berkelanjutan|dampak lingkungan|dampak sosial|emisi"),
    ] },
];
