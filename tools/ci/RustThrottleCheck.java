/**
 * Test pentru RustThrottle, fara server si fara JVM de jucat.
 *
 * Ruleaza pe clsasa compilata din `mods/oxihybrid-core` si verifica cele patru
 * comportamente care intereseaza: poarta e INCHISA la 0 jucatori (ca sa nu mai
 * platim JNI cand nu e treabă), DESCHISA la 70, se INTOARCE inapoi cand sarcina
 * cade, si se deschide dupa debitul de pachete chiar si cu putini jucatori.
 * Masoara si costul apelului, care e tot ce pierde un server mic.
 */
public final class RustThrottleCheck {

    public static void main(String[] a) {
        if ("on".equalsIgnoreCase(System.getProperty("oxi.rust", "auto"))) {
            if (!ro.oxihybrid.core.RustThrottle.worth()) {
                throw new AssertionError("cu -Doxi.rust=on poarta trebuie sa fie mereu deschisa");
            }
            ro.oxihybrid.core.RustThrottle.notePlayers(0);
            if (!ro.oxihybrid.core.RustThrottle.worth()) {
                throw new AssertionError("modul fortat nu trebuie sa se inchida la 0 jucatori");
            }
            System.out.println("RUSTTHROTTLE: modul fortat ON (comutatorul de A/B) = OK");
            System.out.println("RUSTTHROTTLE " + ro.oxihybrid.core.RustThrottle.status());
            return;
        }
        if (ro.oxihybrid.core.RustThrottle.worth()) {
            throw new AssertionError("la 0 jucatori poarta trebuie sa fie INCHISA");
        }
        ro.oxihybrid.core.RustThrottle.notePlayers(70);
        if (!ro.oxihybrid.core.RustThrottle.worth()) {
            throw new AssertionError("la 70 de jucatori poarta trebuie sa fie DESCHISA");
        }
        ro.oxihybrid.core.RustThrottle.notePlayers(10);
        if (ro.oxihybrid.core.RustThrottle.worth()) {
            throw new AssertionError("poarta trebuie sa se inchida inapoi, nu sa ramana blocata");
        }
        long t0 = System.nanoTime();
        while (System.nanoTime() - t0 < 1200000000L) {
            for (int i = 0; i < 200000; i++) {
                ro.oxihybrid.core.RustThrottle.notePacket();
            }
            ro.oxihybrid.core.RustThrottle.worth();
        }
        if (!ro.oxihybrid.core.RustThrottle.worth()) {
            throw new AssertionError("un debit mare de pachete trebuie sa deschida poarta si cu 10 jucatori");
        }
        long e0 = System.nanoTime();
        for (int i = 0; i < 2000000; i++) {
            if (ro.oxihybrid.core.RustThrottle.worth()) {
                continue;
            }
        }
        long ns = (System.nanoTime() - e0) / 2000000L;
        System.out.println("RUSTTHROTTLE: inchis-la-0 / deschis-la-70 / se-inchide-inapoi / deschis-la-pps = OK");
        System.out.println("RUSTTHROTTLE cost/apel = " + ns + " ns");
        System.out.println("RUSTTHROTTLE " + ro.oxihybrid.core.RustThrottle.status());
    }
}
