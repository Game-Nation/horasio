//! Grila trebuie sa eacha acelasi lucru cu oracle-ul si cu sine insasi,
//! pe aceleasi intrari, de cate ori ruleaza.
use oxihybrid_light_pool::{bruteforce, index, reached, spread_parallel, LightGrid, CELLS, MAX_LIGHT, SECTION};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> usize {
        (self.next() % n) as usize
    }
}

fn cladeste(seed: u64, surse: usize, zid: bool) -> (LightGrid, Vec<u8>, Vec<bool>) {
    let mut g = LightGrid::new();
    let mut nivel = vec![0u8; CELLS];
    let mut opac = vec![false; CELLS];
    let mut r = Lcg(seed);
    if zid {
        // un zid opac la jumatate, cu o gaura de trecere
        for y in 0..SECTION {
            for z in 0..SECTION {
                if z != 8 {
                    let i = index(8, y, z);
                    g.set_opaque(i);
                    opac[i] = true;
                }
            }
        }
    }
    for _ in 0..surse {
        let x = r.below(SECTION as u64);
        let y = r.below(SECTION as u64);
        let z = r.below(SECTION as u64);
        let l = 1 + r.below(MAX_LIGHT as u64);
        if g.add_light(x, y, z, l as u8) {
            let i = index(x, y, z);
            if !opac[i] && nivel[i] < l as u8 {
                nivel[i] = l as u8;
            }
        }
    }
    (g, nivel, opac)
}

fn citeste(g: &LightGrid) -> Vec<u8> {
    (0..CELLS).map(|i| g.level(i)).collect()
}

/// prima celula care difera, ca sa nu arunc cu 4096 numere in logul runnerului
fn diferenta(a: &[u8], b: &[u8]) -> Option<usize> {
    (0..a.len().min(b.len())).find(|i| a[*i] != b[*i])
}

#[test]
fn sursa_simplea_imprastie_cu_un_nivel_pe_bloc() {
    let mut g = LightGrid::new();
    assert!(g.add_light(4, 4, 4, 15));
    let munci = g.spread_serial();
    assert_eq!(g.level(index(4, 4, 4)), 15, "sursa isi pastreaza nivelul");
    assert_eq!(g.level(index(5, 4, 4)), 14, "vecinul pierde un nivel");
    assert_eq!(g.level(index(6, 4, 4)), 13, "doi vecini pierd doua niveluri");
    assert_eq!(g.level(index(15, 15, 15)), 0, "la distanta 33 lumina a murit");
    assert_eq!(g.pending(), 0, "dupa propagare nu mai ramane nimic de facut");
    assert!(munci > 0);
}

#[test]
fn opacul_opreste_lumina_si_oracleul_la_fel() {
    let (mut g, nivel, opac) = cladeste(7, 40, true);
    let munci = g.spread_serial();
    assert!(munci > 0, "sursele trebuie sa fi miscat ceva");
    let mut oracle = nivel.clone();
    bruteforce(&mut oracle, &opac);
    let grila = citeste(&g);
    assert_eq!(diferenta(&grila, &oracle), None, "grila cu zid nu canta cu oracle-ul");
    assert!(reached(&g) > 0);
}

#[test]
fn grila_canta_cu_oracle_pe_intrari_aleatorii() {
    for seed in 0..12u64 {
        let (mut g, nivel, opac) = cladeste(seed * 97 + 11, 60, seed % 2 == 0);
        g.spread_serial();
        let mut oracle = nivel.clone();
        bruteforce(&mut oracle, &opac);
        assert_eq!(diferenta(&citeste(&g), &oracle), None, "seed {}: grila != oracle", seed);
    }
}

#[test]
fn paralel_canta_cu_serial_cellula_cu_cellula() {
    for seed in 0..6u64 {
        let (mut a, _, _) = cladeste(seed * 31 + 5, 80, seed % 2 == 0);
        let munci_serial = a.spread_serial();
        let referinta = citeste(&a);

        let mut lot: Vec<LightGrid> = (0..8)
            .map(|_| {
                let (mut g, _, _) = cladeste(seed * 31 + 5, 80, seed % 2 == 0);
                g
            })
            .collect();
        let munci_par = spread_parallel(&mut lot, 4);

        assert_eq!(munci_par, munci_serial * 8, "seed {}: diferenta de celule mutate", seed);
        for (n, g) in lot.iter().enumerate() {
            assert_eq!(diferenta(&citeste(g), &referinta), None, "seed {}: sectiunea {} difera pe calea paralela", seed, n);
        }
    }
}

#[test]
fn o_sursa_slaba_nu_stinge_pe_cea_tare() {
    let mut g = LightGrid::new();
    assert!(g.add_light(3, 3, 3, 15));
    g.spread_serial();
    let dupa_tare = g.sum();
    assert!(!g.add_light(3, 3, 3, 4), "sursa slaba nu trebuie sa schimbe nimic");
    assert_eq!(g.sum(), dupa_tare, "nivelul existent a fost alterat");
    assert!(g.add_light(3, 3, 3, 15) == false, "repetarea aceleiasi surse e noop");
}

#[test]
fn reciclarea_nu_lasa_munca_neterminata() {
    let mut g = LightGrid::new();
    for r in 1..=20u64 {
        g.add_light((r as usize) % SECTION, 2, 2, 15);
        g.spread_serial();
        assert_eq!(g.pending(), 0, "rotunda {} lasă bucketuri pline", r);
    }
    assert!(g.sum() > 0);
}

#[test]
fn sursa_mai_tare_dupa_propagare_tot_urca() {
    // Asta e invarianta pe care bitsetul vechi o incalca: o celula deja in
    // bucket la nivelul 4 nu avea voie sa urce la 15, deci lumina ramanea
    // blocata si grila arata mai intunecat decat oracle-ul.
    for seed in 0..8u64 {
        let (mut g, nivel, opac) = cladeste(seed * 131 + 7, 90, true);
        g.spread_serial();
        // adaug inca o serie de surse, mai puternice, peste grila deja propagata
        let (mut h, _, _) = cladeste(seed * 131 + 7, 90, true);
        h.spread_serial();
        let tarie = citeste(&h);
        for i in 0..CELLS {
            if tarie[i] > 0 {
                let (x, y, z) = (i % SECTION, (i / SECTION) / SECTION, (i / SECTION) % SECTION);
                g.add_light(x, y, z, tarie[i]);
            }
        }
        g.spread_serial();
        let mut oracle = nivel.clone();
        for i in 0..CELLS {
            if oracle[i] < tarie[i] {
                oracle[i] = tarie[i];
            }
        }
        bruteforce(&mut oracle, &opac);
        assert_eq!(diferenta(&citeste(&g), &oracle), None, "seed {}: a doua pasa de lumina gresita", seed);
    }
}

#[test]
fn drumul_nativ_canta_cu_oracle_pe_acelasi_byte_array() {
    // Calea JNI prinde formatul pe care il vede Java: siruri de 4096 de octeti,
    // niveluri in si niveluri afara, acelasi buffer. Testul apasa exact aceiasi
    // intrare prin load_from/write_to si o compara cu oracle-ul.
    for seed in 0..10u64 {
        let (mut g, nivel, opac) = cladeste(seed * 211 + 3, 70, seed % 2 == 0);
        let mut oracle = nivel.clone();
        bruteforce(&mut oracle, &opac);
        let bytes_opac: Vec<u8> = opac.iter().map(|o| if *o { 1 } else { 0 }).collect();
        let mut gazda = nivel.clone();
        assert!(g.load_from(&gazda, &bytes_opac), "load_from a respins o sectiune valida");
        g.spread_serial();
        assert!(g.write_to(&mut gazda), "write_to a respins un buffer valid");
        assert_eq!(diferenta(&gazda, &oracle), None, "seed {}: calea nativa difera de oracle", seed);
    }
}

#[test]
fn o_intrare_gresita_nu_panicheaza() {
    let mut g = LightGrid::new();
    assert!(!g.load_from(&[0u8; 10], &[0u8; 10]), "sectiune mai mica trebuie refuzata");
    let mut buffer = vec![0u8; 3];
    assert!(!g.write_to(&mut buffer), "iesire mai mica trebuie refuzata");
    assert!(g.load_from(&vec![0u8; CELLS], &vec![0u8; CELLS]), "sectiuna valida trebuie acceptata");
    assert_eq!(g.spread_serial(), 0, "o lume fara lumina nu are ce propaga");
}

#[test]
fn formatul_real_nibble_din_java_pastreaza_paritatea() {
    // Mirroring SectionShadow (faza 2b-alfa): Java despacheteaza nibble-ul
    // de 2048 B in 4096 de niveluri cu regula: even = low nibble,
    // odd = high nibble. Testul impacheteaza niveluri aleatoare cu ACEEASI
    // regula, le redescpacheteaza exact cum face Java si verifica ca
    // kernelul pe rezultat = oracle pe nivelurile originale.
    let mut xorshift = 0x9E3779B97F4A7C15u64;
    for seed in 0..16u64 {
        xorshift ^= xorshift << 13;
        xorshift ^= xorshift >> 7;
        xorshift ^= xorshift << 17;
        xorshift = xorshift.wrapping_add(seed);
        // niveluri de start reale: cateva surse in 0..=15 pe sectiune
        let mut nivel = vec![0u8; CELLS];
        for s in 0..8 {
            let poz = ((xorshift >> (s * 5)) as usize) % CELLS;
            nivel[poz] = ((xorshift >> (s * 3)) & 15) as u8;
        }
        // impachetare + redescpachetare EXACT ca in SectionShadow.java
        let mut packed = vec![0u8; CELLS / 2];
        for i in 0..CELLS {
            let v = nivel[i] & 15;
            if i & 1 == 0 {
                packed[i >> 1] |= v;
            } else {
                packed[i >> 1] |= v << 4;
            }
        }
        let mut unpacked = vec![0u8; CELLS];
        for i in 0..CELLS {
            let b = packed[i >> 1];
            unpacked[i] = if i & 1 == 0 { b & 0xF } else { (b >> 4) & 0xF };
        }
        // paritate: kernelul pe unpacked == bruteforce pe nivelurile initiale
        let mut opac = vec![false; CELLS];
        let mut oracle = nivel.clone();
        bruteforce(&mut oracle, &opac);
        let bytes_opac: Vec<u8> = opac.iter().map(|o| if *o { 1 } else { 0 }).collect();
        let mut g = LightGrid::new();
        assert!(g.load_from(&unpacked, &bytes_opac), "seed {}: load_from a respins", seed);
        g.spread_serial();
        let mut gazda = unpacked.clone();
        assert!(g.write_to(&mut gazda), "seed {}: write_to a respins", seed);
        assert_eq!(
            diferenta(&gazda, &oracle),
            None,
            "seed {}: drumul nibble real (Java) -> kernel difera de oracle",
            seed
        );
    }
}
