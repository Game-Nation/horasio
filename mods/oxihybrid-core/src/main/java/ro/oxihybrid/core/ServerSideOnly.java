package ro.oxihybrid.core;

import java.util.function.BiPredicate;
import java.util.function.Supplier;
import java.util.logging.Logger;

/**
 * Declaratia ca modulul nostru NU cere nimic de la client.
 *
 * <p><b>Problema, in cuvinte simple.</b> Criteriul numarul unu al proiectului e
 * ca jucatorul sa intre cu <b>client Forge 1.16.5 normal, cu modurile
 * proprietarului, fara niciun fisier de-al nostru</b>. In Forge 1.16.5 orice mod
 * de pe server este anuntat in handshake-ul FML (canalul
 * <code>FORGE|HANDSHAKE</code>), iar daca acel mod lipseste de pe client, FML
 * refuaza conectarea cu „missing mod(s)" — nu conteaza ca modului nu-i trebuie
 * client. Exista singura iesire: <b>modul de pe server sa declare el insusi ca
 * e server-side</b>, prin punctul de extensie <code>DisplayTest</code> cu
 * varianta magica <code>IGNORESERVERONLY</code> si o predicate care accepta
 * orice parte cealalta.</p>
 *
 * <p><b>De ce reflexie si nu import direct.</b> Restul proiectului se compile cu
 * un JDK gol impotriva unui jar hibrid (vezi <code>tools/ci/javac_check.sh</code>).
 * Un <code>import net.minecraftforge.fml...</code> ar face ca aceasta clase sa
 * ceara classpath complet de Forge ca sa se compile. Reflexia traieste cu orice,
 * iar cand Forge chiar exista (adica pe server) gaseste exact lucrurile de care
 * are nevoie.</p>
 *
 * <p><b>Cum se stie ca a functionat.</b> Un singur rand in log, la boot:
 * <code>OxiHybrid client: <b>acceptat</b>, varianta=IGNORESERVERONLY</code> cand
 * Forge a inregistrat declaratia, sau un motiv explicit cand nu. Fara randul
 * acela, un operator nu are cum sa stie daca un client simplu va fi primit.</p>
 *
 * <p><b>Ce nu face.</b> Nu atinge protocolul, nu adauga canale, nu schimba
 * ID-uri de bloc, nu trimite nimic clientului. Spune doar unui singur
 * validator: „clientul nu trebuie sa aiba acest mod".</p>
 */
public final class ServerSideOnly {

    /** Cuvantul pe care FML 1.16.5 il citeste ca „mod doar de pe server". */
    static final String MAGIC = "IGNORESERVERONLY";

    private ServerSideOnly() {
    }

    /**
     * Inregistreaza declaratia. Nu arunca niciodata: daca Forge are alti
     * compusi, ramane comportamentul vechi, iar motivul se printeaza.
     *
     * @param log logger-ul modului, pentru dovada in console
     * @return true daca Forge a primit declaratia
     */
    public static boolean declare(Logger log) {
        try {
            final Class<?> ctxCls = Class.forName("net.minecraftforge.fml.ModLoadingContext");
            final Object ctx = ctxCls.getMethod("get").invoke(null);
            if (ctx == null) {
                log.info("OxiHybrid client: ModLoadingContext.get() a intoars null, "
                        + "declaratia server-side nu s-a inregistrat");
                return false;
            }
            final Class<?> display = Class.forName("net.minecraftforge.fml.IExtensionPoint$DisplayTest");

            final Supplier<String> versiune = new Supplier<String>() {
                @Override
                public String get() {
                    return MAGIC;
                }
            };
            final BiPredicate<String, Boolean> oriceClient = new BiPredicate<String, Boolean>() {
                @Override
                public boolean test(String remote, Boolean isServer) {
                    return true;
                }
            };
            final Object test = display
                    .getConstructor(Supplier.class, BiPredicate.class)
                    .newInstance(versiune, oriceClient);

            final Supplier<Object> fabrica = new Supplier<Object>() {
                @Override
                public Object get() {
                    return test;
                }
            };
            ctxCls.getMethod("registerExtensionPoint", Class.class, Supplier.class)
                    .invoke(ctx, display, fabrica);
            log.info("OxiHybrid client: acceptat, varianta=" + MAGIC
                    + " (clientul Forge normal, fara modul nostru, poate intra)");
            return true;
        } catch (Throwable t) {
            // Fail-open, ca peste tot in proiect: o declaratie care nu merge nu
            // opreste serverul, dar trebuie sa se vada ca nu a mers.
            log.info("OxiHybrid client: DECLARATIA SERVER-SIDE A ESUAT: " + t
                    + " — un client fara acest mod poate fi refuzat de FML");
            return false;
        }
    }
}
