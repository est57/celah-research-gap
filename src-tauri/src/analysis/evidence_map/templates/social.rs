//! Education, management, psychology and the social sciences.

use super::{AxisDef, PLACE};

pub const AXES: [AxisDef; 4] = [
    AxisDef { id: "Pendekatan penelitian", en: "Research approach", rows: &[
        ("Eksperimen", "Experiment", "experiment|experimental|quasi experiment*|control group|pretest|randomized|randomised|eksperimen*|kelas kontrol|kelompok kontrol"),
        ("Survei kuantitatif", "Quantitative survey", "survey*|questionnaire*|structural equation|regression|quantitative|correlational|survei|kuesioner|angket|kuantitatif|regresi|korelasional"),
        ("Kualitatif", "Qualitative", "qualitative|interview*|focus group*|ethnograph*|phenomenolog*|grounded theory|thematic analysis|kualitatif|wawancara|etnografi|fenomenologi"),
        ("Metode campuran", "Mixed methods", "mixed method*|sequential explanatory|triangulation|metode campuran|penelitian campuran"),
        ("Studi kasus", "Case study", "case study|case studies|studi kasus"),
        ("Penelitian tindakan", "Action research", "action research|participatory research|penelitian tindakan*|ptk"),
        ("Penelitian pengembangan", "Design and development", "research and development|design based research|addie|instructional design|borg and gall|penelitian pengembangan|model 4d"),
        ("Tinjauan pustaka", "Literature review", "literature review|systematic review|scoping review|meta analys*|bibliometric*|this review|studi literatur|tinjauan pustaka|kajian pustaka"),
        ("Analisis dokumen dan wacana", "Document and discourse analysis", "content analysis|discourse analysis|document analysis|policy analysis|critical discourse|analisis isi|analisis wacana|analisis dokumen|analisis kebijakan"),
        ("Data sekunder", "Secondary data", "secondary data|panel data|census|longitudinal data|national survey|administrative data|pisa|data sekunder|data panel|sensus"),
    ] },
    AxisDef { id: "Partisipan", en: "Participants", rows: &[
        ("Anak usia dini", "Early childhood", "preschool*|early childhood|kindergarten*|young children|anak usia dini|paud|taman kanak kanak"),
        ("Siswa sekolah dasar", "Primary school pupils", "primary school*|elementary school*|elementary student*|sekolah dasar|siswa sd|madrasah ibtidaiyah"),
        ("Siswa sekolah menengah", "Secondary school students", "secondary school*|high school*|middle school*|vocational school*|sekolah menengah|siswa sma|siswa smp|siswa smk|madrasah aliyah"),
        ("Mahasiswa", "University students", "university student*|college student*|undergraduate*|higher education|postgraduate*|mahasiswa|perguruan tinggi"),
        ("Guru dan dosen", "Teachers and lecturers", "teacher*|lecturer*|educators|faculty members|instructors|guru|dosen|pendidik"),
        ("Karyawan dan pimpinan", "Employees and managers", "employee*|workers|managers|leaders|workforce|karyawan|pegawai|pekerja|manajer|pimpinan"),
        ("Pelaku usaha", "Business owners", "entrepreneur*|smes|small businesses|small and medium|startups|umkm|wirausaha*|pelaku usaha"),
        ("Konsumen", "Consumers", "consumer*|customer*|buyers|tourists|konsumen|pelanggan|wisatawan"),
        ("Keluarga dan orang tua", "Families and parents", "parent|parents|family|families|mothers|couples|orang tua|keluarga|pasangan suami istri"),
        ("Masyarakat dan warga", "Communities and citizens", "community|communities|citizens|villagers|residents|voters|masyarakat|warga|desa|komunitas"),
        ("Kelompok rentan", "Vulnerable groups", "disabilit*|special needs|refugee*|migrant*|minorit*|poverty|low income|disabilitas|berkebutuhan khusus|kemiskinan|minoritas"),
    ] },
    PLACE,
    AxisDef { id: "Variabel hasil", en: "Outcome variable", rows: &[
        ("Hasil belajar", "Learning outcomes", "learning outcome*|academic achievement|academic performance|student achievement|test scores|hasil belajar|prestasi belajar|prestasi akademik"),
        ("Motivasi dan keterlibatan", "Motivation and engagement", "motivation*|engagement|participation|interest in|motivasi|keterlibatan|partisipasi|minat"),
        ("Keterampilan berpikir", "Thinking skills", "critical thinking|problem solving|creativity|higher order thinking|computational thinking|literacy|berpikir kritis|pemecahan masalah|kreativitas|literasi"),
        ("Sikap dan persepsi", "Attitudes and perceptions", "attitude*|perception*|perceived|beliefs|acceptance|trust|sikap|persepsi|kepercayaan|penerimaan"),
        ("Kinerja kerja", "Work performance", "job performance|employee performance|organizational performance|firm performance|productivity|kinerja karyawan|kinerja pegawai|kinerja perusahaan|produktivitas"),
        ("Kepuasan dan loyalitas", "Satisfaction and loyalty", "satisfaction|loyalty|commitment|turnover intention|purchase intention|kepuasan|loyalitas|komitmen|niat beli"),
        ("Kesejahteraan psikologis", "Psychological wellbeing", "well being|wellbeing|stress|anxiety|burnout|depression|self efficacy|resilience|kesejahteraan|stres|kecemasan|efikasi diri|resiliensi"),
        ("Karakter dan nilai", "Character and values", "character education|moral|morals|values|religio*|ethic*|karakter|akhlak|nilai nilai|religius*|etika"),
        ("Ketimpangan dan inklusi", "Inequality and inclusion", "inequalit*|inclusion|inclusive|gender|equity|discrimination|social justice|ketimpangan|inklusi*|kesetaraan|diskriminasi"),
        ("Tata kelola dan kebijakan", "Governance and policy", "governance|policy implementation|accountability|public service*|corruption|tata kelola|implementasi kebijakan|akuntabilitas|pelayanan publik|korupsi"),
    ] },
];
