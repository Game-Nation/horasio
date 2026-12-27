package ro.oxihybrid.launcher;

/**
 * OxiMC Launcher — the thin jar wrapper around the native Rust engine.
 *
 * Some hosts and panels insist on starting "a .jar". This one exists only
 * to satisfy them: it starts the native binary (the real server) and keeps
 * it alive, restarting on crash, exactly like the owner's start.sh loop.
 * The engine is Rust; this jar is the doorbell.
 *
 * Env:
 *   OXIMC_BIN   path to the native server binary   (default ./oxi-mc-server)
 *   OXI_GATE_BIN path to the ping gate binary      (optional)
 *   OXI_GATE_PORT public port for the gate         (optional; gate on, backend behind)
 * Args are passed through to the binary (listen address, etc).
 */
public final class OxiMcLauncher {
    public static void main(String[] args) throws Exception {
        String bin = env("OXIMC_BIN", "./oxi-mc-server");
        String gate = env("OXI_GATE_BIN", "");
        String gatePort = env("OXI_GATE_PORT", "");

        System.out.println("[oximc-launcher] jar subtire pornit — motorul e " + bin);

        Process gateProc = null;
        if (!gate.isEmpty() && !gatePort.isEmpty()) {
            String backendPort = args.length > 0 ? args[0].replaceAll(".*:", "") : "25565";
            ProcessBuilder gb = new ProcessBuilder(gate, "0.0.0.0:" + gatePort, "127.0.0.1:" + backendPort);
            gb.inheritIO();
            gateProc = gb.start();
            System.out.println("[oximc-launcher] ping gate pe portul public " + gatePort + " (pingul nu mai trece prin JVM)");
        }

        // Without the gate: pass the caller's arguments through, expanding a
        // bare port ("25567") into a listen address ("0.0.0.0:25567") because
        // the engine binds an ip:port, not a port. With the gate: the engine
        // stays on the backend address and the gate owns the public port.
        String[] cmd;
        if (gateProc != null) {
            cmd = new String[]{bin, "127.0.0.1:" + env("OXI_BACKEND_PORT", "25565")};
        } else {
            cmd = new String[1 + args.length];
            cmd[0] = bin;
            for (int i = 0; i < args.length; i++) {
                cmd[1 + i] = args[i].matches("\\d+") ? "0.0.0.0:" + args[i] : args[i];
            }
        }

        while (true) {
            ProcessBuilder pb = new ProcessBuilder(cmd);
            pb.inheritIO();
            Process p = pb.start();
            long started = System.currentTimeMillis();
            int code = p.waitFor();
            System.out.println("[oximc-launcher] motorul a iesit cu codul " + code
                    + " dupa " + (System.currentTimeMillis() - started) / 1000 + " s — repornesc in 3 s");
            Thread.sleep(3000);
        }
    }

    private static String env(String k, String dflt) {
        String v = System.getenv(k);
        return (v == null || v.isEmpty()) ? dflt : v;
    }
}
