package ro.oxihybrid.core.nav;

import org.junit.jupiter.api.Test;

import ro.oxihybrid.core.hook.TickBudgetHook;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

/**
 * rs-259 — teste pure pentru umbra Navigator: coridor unic, grila,
 * potrivirea rutei, limite onest-constante, receipt. Fara Minecraft,
 * fara natives. Testul calculeaza, nu hardcodeaza.
 */
class NavigatorShadowTest {

    private static int[] orthoX() {
        return new int[]{10, 11, 12, 12, 12, 13};
    }

    private static int[] orthoZ() {
        return new int[]{20, 20, 20, 21, 22, 22};
    }

    @Test
    void purelyOrthogonalAcceptsOnlyUnitSteps() {
        assertTrue(NavigatorShadow.purelyOrthogonal(orthoX(), orthoZ()));
        int[] x = {0, 1, 3};
        int[] z = {0, 0, 0};
        assertFalse(NavigatorShadow.purelyOrthogonal(x, z), "pas de 2 = nu");
        int[] xd = {0, 1, 2};
        int[] zd = {0, 1, 2};
        assertFalse(NavigatorShadow.purelyOrthogonal(xd, zd), "diagonale = nu");
    }

    @Test
    void corridorGridBlocksEverythingButThePath() {
        int[] x = {5, 6, 6, 6};
        int[] z = {10, 10, 11, 11};
        int[] dims = new int[2];
        int[] origin = new int[2];
        int[] grid = NavigatorShadow.corridorGrid(x, z, dims, origin);
        assertNotNull(grid);
        assertEquals(2, dims[0]);
        assertEquals(2, dims[1]);
        assertEquals(5, origin[0]);
        assertEquals(10, origin[1]);
        int walkable = 0;
        for (int v : grid) {
            if (v == 0) {
                walkable++;
            }
        }
        assertEquals(3, walkable, "celulele UNICE ale drumului (dublul (6,11) conteaza o data)");
        assertEquals(4, grid.length, "fereastra 2x2 = 4 celule");
    }

    @Test
    void corridorGridRefusesWindowsBeyondKernelBounds() {
        int[] x = {0, 70};
        int[] z = {0, 70};
        int[] dims = new int[2];
        int[] origin = new int[2];
        assertNull(NavigatorShadow.corridorGrid(x, z, dims, origin),
                "71x71 = 5041 > 4096 => null (onest, contorizat)");
    }

    @Test
    void routeMatchesChecksTheWholeSequence() {
        int[] x = {3, 4, 4};
        int[] z = {7, 7, 8};
        int w = 2;
        int xmin = 3;
        int zmin = 7;
        // packed row*w+col pentru (x,z): (3,7)=0*2+0=0, (4,7)=1, (4,8)=3
        int[] route = {0, 1, 3};
        assertTrue(NavigatorShadow.routeMatches(route, 3, x, z, w, xmin, zmin));
        assertFalse(NavigatorShadow.routeMatches(route, 2, x, z, w, xmin, zmin),
                "lungime diferita = nu");
        int[] routeWrong = {0, 3, 1};
        assertFalse(NavigatorShadow.routeMatches(routeWrong, 3, x, z, w, xmin, zmin),
                "ordine schimbata = nu");
    }

    @Test
    void silentWithoutNativesAndNullMobs() {
        NavigatorShadow.onAiStep(null);
        NavigatorShadow.onAiStep(new Object());
        String r = NavigatorShadow.receipt();
        assertTrue(r.contains("navigator_faza1"), "receipt cu numele fazei");
        assertTrue(r.contains("spectator"), "promisiunea: nimic in world");
        assertTrue(r.contains("verificate 0"), "fara natives: nimic verificat");
        assertTrue(r.contains("rs-260"), "pasul urmator numit");
        assertFalse(r.contains("null"));
    }

    @Test
    void constantsAreHonest() throws Exception {
        assertEquals(64, NavigatorShadow.class.getDeclaredField("CAP").getInt(null));
        assertEquals(16, NavigatorShadow.class.getDeclaredField("SAMPLE").getInt(null));
        assertEquals(4096, NavigatorShadow.class.getDeclaredField("MAX_CELLS").getInt(null));
    }

    @Test
    void tickBudgetReceiptSpeaksTheTruth() {
        TickBudgetHook.onTickEnd();
        TickBudgetHook.onTickStart();
        TickBudgetHook.onTickEnd();
        String r = TickBudgetHook.receipt();
        assertTrue(r.contains("tick_budget_faza1"));
        assertTrue(r.contains("50 ms"));
        assertTrue(r.contains("tickuri 1"), "far-a start nu conta; cu start+end = 1");
        assertTrue(r.contains("cens boot"));
        TickBudgetHook.onTickEnd();
        assertEquals(TickBudgetHook.receipt(), TickBudgetHook.receipt(),
                "receipt determinist fara tick-uri active");
    }
}
