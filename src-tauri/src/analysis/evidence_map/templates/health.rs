//! Medicine, nursing and public health.

use super::{AxisDef, PLACE};

pub const AXES: [AxisDef; 4] = [
    AxisDef { id: "Desain studi", en: "Study design", rows: &[
        ("Uji acak terkendali", "Randomised controlled trial", "randomized controlled|randomised controlled|randomized trial|randomised trial|randomized clinical|randomised clinical|placebo|double blind|uji acak|uji klinis"),
        ("Kuasi-eksperimen", "Quasi-experiment", "quasi experiment*|pre post|before and after study|pretest posttest|non randomized|kuasi eksperimen|pre eksperimen|pra eksperimen"),
        ("Kohort", "Cohort", "cohort|follow up study|longitudinal|prospective study|kohort"),
        ("Kasus-kontrol", "Case-control", "case control|case controlled|kasus kontrol"),
        ("Potong lintang", "Cross-sectional", "cross sectional|prevalence study|prevalence survey|potong lintang|survei analitik"),
        ("Laporan kasus", "Case report", "case report*|case series|we report a case|year old man|year old woman|year old male|year old female|year old boy|year old girl|laporan kasus|seri kasus"),
        ("Kualitatif", "Qualitative", "qualitative|interviews|focus group*|phenomenolog*|kualitatif|wawancara|fenomenologi"),
        ("Tinjauan dan meta-analisis", "Review and meta-analysis", "systematic review|meta analys*|scoping review|literature review|this review|narrative review|tinjauan sistematis|studi literatur|tinjauan pustaka"),
        ("Uji diagnostik", "Diagnostic study", "diagnostic accuracy|sensitivity and specificity|receiver operating|diagnostic performance|uji diagnostik|sensitivitas dan spesifisitas"),
        ("Laboratorium", "Laboratory", "in vitro|in vivo|mice|mouse model|murine|cell line*|assay*|isolates were|uji laboratorium|hewan coba"),
        ("Pemodelan dan data besar", "Modelling and big data", "machine learning|deep learning|mathematical model*|simulation*|electronic health records|registry data|pembelajaran mesin|pemodelan"),
        ("Evaluasi ekonomi", "Economic evaluation", "cost effective*|cost utility|cost benefit|economic evaluation|budget impact|efektivitas biaya|evaluasi ekonomi"),
    ] },
    AxisDef { id: "Populasi", en: "Population", rows: &[
        ("Bayi dan balita", "Infants and toddlers", "infant*|neonat*|newborn*|toddler*|under five|preterm|bayi|balita|neonatus"),
        ("Anak dan remaja", "Children and adolescents", "child|children|childhood|pediatric*|paediatric*|adolescen*|school aged|teenager*|anak|remaja"),
        ("Dewasa", "Adults", "adult|adults|middle aged|orang dewasa|usia produktif"),
        ("Lansia", "Older adults", "elderly|older adults|older people|older patients|geriatric*|aged 65|lansia|lanjut usia"),
        ("Ibu hamil dan menyusui", "Pregnant and lactating women", "pregnan*|maternal|postpartum|breastfeeding|lactating|antenatal|ibu hamil|kehamilan|ibu menyusui|nifas"),
        ("Orang dengan HIV", "People with HIV", "hiv|aids patients|odha|antiretroviral"),
        ("Orang dengan diabetes", "People with diabetes", "diabetes|diabetic|diabetics|diabetisi|penderita diabetes"),
        ("Tenaga kesehatan", "Health workers", "health workers|healthcare workers|health care workers|nurses|physicians|midwives|health professionals|tenaga kesehatan|perawat|bidan"),
        ("Masyarakat rentan", "Vulnerable groups", "prison*|inmates|migrant*|refugee*|homeless|indigenous|slum|low income|narapidana|pengungsi|kelompok rentan|masyarakat adat"),
        ("Masyarakat umum", "General population", "general population|community based|households|population based|community dwelling|masyarakat|rumah tangga"),
        ("Hewan", "Animals", "mice|mouse|murine|rats|rat model|cattle|bovine|guinea pigs|rabbits|macaque*|tikus|mencit|sapi|hewan coba"),
    ] },
    PLACE,
    AxisDef { id: "Luaran", en: "Outcome", rows: &[
        ("Kematian dan kelangsungan hidup", "Mortality and survival", "mortality|death|deaths|survival|case fatality|kematian|mortalitas|kelangsungan hidup"),
        ("Prevalensi dan kejadian", "Prevalence and incidence", "prevalence|incidence|epidemiolog*|burden of|prevalensi|insiden*|kejadian"),
        ("Keberhasilan pengobatan", "Treatment outcome", "treatment outcome*|treatment success|cure rate|remission|recovery|efficacy|clinical improvement|keberhasilan pengobatan|kesembuhan|efikasi"),
        ("Ketepatan diagnosis", "Diagnostic accuracy", "sensitivity|specificity|diagnostic accuracy|detection|auc|akurasi diagnosis|sensitivitas|spesifisitas"),
        ("Kepatuhan", "Adherence", "adherence|compliance|default*|loss to follow up|lost to follow up|kepatuhan|putus obat"),
        ("Keamanan dan efek samping", "Safety and adverse effects", "adverse|side effects|toxicity|safety|complication*|efek samping|toksisitas|komplikasi|keamanan"),
        ("Kualitas hidup", "Quality of life", "quality of life|well being|wellbeing|functional status|kualitas hidup|kesejahteraan"),
        ("Kesehatan mental", "Mental health", "depression|anxiety|mental health|psychological|stress|depresi|kecemasan|kesehatan mental|stres"),
        ("Pengetahuan dan perilaku", "Knowledge and behaviour", "knowledge|attitude*|awareness|health behaviour*|health behavior*|stigma|pengetahuan|sikap|perilaku"),
        ("Biaya dan akses layanan", "Cost and access to care", "cost|costs|access to care|health services|health system*|expenditure|biaya|akses layanan|pelayanan kesehatan"),
    ] },
];
