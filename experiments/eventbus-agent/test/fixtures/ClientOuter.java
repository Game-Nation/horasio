package fixtures;
/** Synthetic nested fixture; no game or mod code. */
public class ClientOuter {
    public static class Handler {
        public int count;
        @net.minecraftforge.eventbus.api.SubscribeEvent
        public void onEvent(net.minecraftforge.eventbus.api.Event event) { count++; }
    }
}
