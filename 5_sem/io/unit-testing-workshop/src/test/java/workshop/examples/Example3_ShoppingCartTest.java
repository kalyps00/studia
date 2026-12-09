package workshop.examples;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Disabled;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Nested;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;

/**
 * EXAMPLE 3 - testing an object that has STATE.
 *
 * Shows:
 *  - @BeforeEach: code that runs before EVERY test (a fresh object for each test),
 *  - @Nested:     grouping tests by the starting situation ("given an empty cart", "given a cart with items"),
 *  - checking that a rejected operation does NOT change the state,
 *  - how a failing test looks (see the @Disabled test at the bottom).
 *
 * Run only this class:   ./gradlew test --tests "*Example3*"
 */
class Example3_ShoppingCartTest {

    private ShoppingCart cart;

    @BeforeEach
    void createEmptyCart() {
        cart = new ShoppingCart();
    }

    @Test
    void newCartIsEmptyAndCostsNothing() {
        assertTrue(cart.isEmpty());
        assertEquals(0, cart.totalCents());
    }

    @Test
    void totalIsUnitPriceTimesQuantitySummedOverLines() {
        cart.addItem("apple", 150, 4);   // 6.00
        cart.addItem("bread", 399, 1);   // 3.99

        assertEquals(999, cart.totalCents());
    }

    @Test
    void addingTheSameItemTwiceIncreasesQuantityInsteadOfAddingALine() {
        cart.addItem("apple", 150, 2);
        cart.addItem("apple", 150, 3);

        assertEquals(1, cart.numberOfLines());
        assertEquals(5, cart.quantityOf("apple"));
    }

    @Test
    void removingAnUnknownItemDoesNothing() {
        cart.addItem("apple", 150, 2);

        cart.removeItem("banana");

        assertEquals(300, cart.totalCents());
    }

    @Nested
    @DisplayName("quantity validation (allowed range: 1..99)")
    class QuantityValidation {

        @ParameterizedTest
        @ValueSource(ints = {1, 2, 98, 99})
        void quantitiesInRangeAreAccepted(int quantity) {
            cart.addItem("apple", 100, quantity);

            assertEquals(quantity, cart.quantityOf("apple"));
        }

        @ParameterizedTest
        @ValueSource(ints = {Integer.MIN_VALUE, -1, 0, 100, Integer.MAX_VALUE})
        void quantitiesOutOfRangeAreRejected(int quantity) {
            assertThrows(IllegalArgumentException.class, () -> cart.addItem("apple", 100, quantity));
        }
    }

    @Nested
    @DisplayName("given a cart that already contains 98 apples")
    class CartWithItems {

        @BeforeEach
        void addApples() {
            // Runs AFTER the outer @BeforeEach, so 'cart' already exists.
            cart.addItem("apple", 100, 98);
        }

        @Test
        void addingOneMoreReachesTheMaximum() {
            cart.addItem("apple", 100, 1);

            assertEquals(99, cart.quantityOf("apple"));
        }

        @Test
        void exceedingTheMaximumIsRejectedAndTheCartIsUnchanged() {
            assertThrows(IllegalArgumentException.class, () -> cart.addItem("apple", 100, 2));

            // A rejected operation must leave the object exactly as it was. Always check this!
            assertEquals(98, cart.quantityOf("apple"));
            assertEquals(9800, cart.totalCents());
        }
    }

    // This test is WRONG on purpose (the expected value is a typo). Remove the @Disabled line,
    // run the tests and read the failure message: "expected: <1000> but was: <999>".
    // This is why assertEquals takes (EXPECTED, ACTUAL) in this order.
    @Disabled("Remove this line to see what a failing test looks like")
    @Test
    void demoOfAFailingTest() {
        cart.addItem("apple", 150, 4);
        cart.addItem("bread", 399, 1);

        assertEquals(1000, cart.totalCents());
    }
}
