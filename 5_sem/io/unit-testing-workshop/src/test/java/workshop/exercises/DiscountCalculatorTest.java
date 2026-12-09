package workshop.exercises;

import static org.junit.jupiter.api.Assertions.assertEquals;

import org.junit.jupiter.api.Test;

/**
 * EXERCISE 3 - Discounts (decision table testing). Specification: README.html, section "Exercise 3".
 *
 * Suggested steps:
 *  1. Conditions: loyalty member (Y/N), large order (Y/N), coupon (Y/N) -> 8 combinations (rules).
 *  2. For each rule work out the expected final price BY HAND for a concrete order total.
 *  3. Pick order totals that make the rules distinguishable (e.g. where the coupon is better
 *     than the percentage discount and where it is worse).
 *  4. Add boundary tests for the large-order threshold, rounding, very small and very large totals.
 *
 * Run only this class:   ./gradlew test --tests "*DiscountCalculator*"
 */
class DiscountCalculatorTest {

    private final DiscountCalculator calculator = new DiscountCalculator();

    // Starter test - this one passes. Use it as a template.
    @Test
    void noDiscountForRegularCustomerWithSmallOrderAndNoCoupon() {
        int price = calculator.finalPriceCents(10000, false, false);

        assertEquals(10000, price);
    }

    // TODO one test per rule of the decision table (a @CsvSource table works great here)

    // TODO boundaries and error guessing
}
