package workshop.examples;

import java.util.ArrayList;
import java.util.List;

/**
 * Reference example of an object WITH STATE (used in ShoppingCartTest).
 * This class is believed to be correct.
 *
 * Money is stored as whole cents in an int - never use floating point numbers for money
 * (0.1 + 0.2 != 0.3 in almost every programming language).
 *
 * Specification:
 *  - a new cart is empty and its total is 0,
 *  - addItem(name, unitPriceCents, quantity) adds a line to the cart,
 *      * name must not be null or blank,
 *      * unit price must be >= 0, quantity must be between 1 and 99 (inclusive),
 *      * otherwise IllegalArgumentException is thrown and the cart is not changed,
 *  - adding an item with a name that is already in the cart increases its quantity
 *    (the price of the first addition is kept); the resulting quantity must still be <= 99,
 *  - removeItem(name) removes the whole line; removing an unknown item does nothing,
 *  - totalCents() = sum of (unit price * quantity) of all lines.
 */
public class ShoppingCart {

    public static final int MAX_QUANTITY = 99;

    private static class Line {
        final String name;
        final int unitPriceCents;
        int quantity;

        Line(String name, int unitPriceCents, int quantity) {
            this.name = name;
            this.unitPriceCents = unitPriceCents;
            this.quantity = quantity;
        }
    }

    private final List<Line> lines = new ArrayList<>();

    public void addItem(String name, int unitPriceCents, int quantity) {
        if (name == null || name.isBlank()) {
            throw new IllegalArgumentException("name must not be blank");
        }
        if (unitPriceCents < 0) {
            throw new IllegalArgumentException("price must not be negative");
        }
        if (quantity < 1 || quantity > MAX_QUANTITY) {
            throw new IllegalArgumentException("quantity must be between 1 and " + MAX_QUANTITY);
        }

        Line existing = findLine(name);
        if (existing == null) {
            lines.add(new Line(name, unitPriceCents, quantity));
            return;
        }
        if (existing.quantity + quantity > MAX_QUANTITY) {
            throw new IllegalArgumentException("quantity must be between 1 and " + MAX_QUANTITY);
        }
        existing.quantity = existing.quantity + quantity;
    }

    public void removeItem(String name) {
        Line existing = findLine(name);
        if (existing != null) {
            lines.remove(existing);
        }
    }

    /** Returns the quantity of the given item, or 0 if it is not in the cart. */
    public int quantityOf(String name) {
        Line existing = findLine(name);
        return existing == null ? 0 : existing.quantity;
    }

    public int numberOfLines() {
        return lines.size();
    }

    public boolean isEmpty() {
        return lines.isEmpty();
    }

    public int totalCents() {
        int total = 0;
        for (Line line : lines) {
            total = total + line.unitPriceCents * line.quantity;
        }
        return total;
    }

    private Line findLine(String name) {
        for (Line line : lines) {
            if (line.name.equals(name)) {
                return line;
            }
        }
        return null;
    }
}
