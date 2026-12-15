package ro.oxihybrid.compat;

/** Naming only: do not load an enclosing class just to build an event wrapper name. */
public final class SafeName {
    private SafeName() {}

    /**
     * Return a legal generated-name fragment based on a binary class name.
     * This is deliberately NOT a general replacement for Class.getSimpleName().
     * Only event wrapper diagnostic names use it; a unique counter remains in
     * Forge's enclosing method. The result may differ for nested/local/arrays.
     */
    public static String fragment(Class<?> type) {
        if (type.isArray()) {
            // Array class names contain characters illegal in JVM class names.
            return fragment(type.getComponentType()) + "Array";
        }
        String name = type.getName();
        int index = Math.max(name.lastIndexOf('.'), name.lastIndexOf('$'));
        String fragment = name.substring(index + 1);
        // Guard the generated JVM internal class name even for unusual classes.
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < fragment.length(); i++) {
            char c = fragment.charAt(i);
            out.append(c == '/' || c == ';' || c == '[' || c == '.' ? '_' : c);
        }
        return out.toString();
    }
}
