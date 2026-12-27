package ro.oxihybrid.trackerkernel;

import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.util.Set;
import net.minecraft.entity.Entity;
import net.minecraft.entity.player.ServerPlayerEntity;

/**
 * Read-only check, no server boot. Confirms that the names the draft mixin shadows
 * resolve on the real ChunkManager$EntityTracker class with the expected types, which is
 * what Mixin needs at apply time. Prints REFLECT ok or REFLECT FAIL lines.
 */
public final class TrackerKernelReflectCheck {
    public static void main(String[] args) throws Exception {
        Class<?> c = Class.forName("net.minecraft.world.server.ChunkManager$EntityTracker", false,
                TrackerKernelReflectCheck.class.getClassLoader());
        int fails = 0;
        Field players = c.getDeclaredField("field_219406_f");
        if (!Set.class.isAssignableFrom(players.getType())) { System.out.println("REFLECT FAIL field_219406_f type " + players.getType()); fails++; }
        Field entity = c.getDeclaredField("field_219403_c");
        if (!Entity.class.isAssignableFrom(entity.getType())) { System.out.println("REFLECT FAIL field_219403_c type " + entity.getType()); fails++; }
        Method pair = c.getDeclaredMethod("func_219400_b", ServerPlayerEntity.class);
        Method untrack = c.getDeclaredMethod("func_219399_a", ServerPlayerEntity.class);
        System.out.println("REFLECT field field_219406_f " + players.getType().getName());
        System.out.println("REFLECT field field_219403_c " + entity.getType().getName());
        System.out.println("REFLECT method func_219400_b " + pair);
        System.out.println("REFLECT method func_219399_a " + untrack);
        System.out.println(fails == 0 ? "REFLECT ok" : "REFLECT FAIL count=" + fails);
        if (fails != 0) System.exit(1);
    }
}
