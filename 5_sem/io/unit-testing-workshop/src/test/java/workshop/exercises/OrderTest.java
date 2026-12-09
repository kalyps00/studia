package workshop.exercises;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;

import org.junit.jupiter.api.Test;
import workshop.exercises.Order.Status;

/**
 * EXERCISE 2 - Order lifecycle (state transition testing). Specification: README.html, section "Exercise 2".
 *
 * Suggested steps:
 *  1. Draw the state diagram from the specification (5 states, 4 operations).
 *  2. Write the full state table: every state x every operation = 20 cells.
 *     Each cell is either a valid transition (new state) or "rejected".
 *  3. Write one test per cell. Do not forget to check ALL observable outputs:
 *     the new status AND the refund flag - also after a rejected operation.
 *
 * Tip: a helper method that brings a new order into a given state keeps the tests short, e.g.
 *     private Order orderIn(Status status) { ... }
 * A parameterized test with @EnumSource (or @CsvSource) can cover many cells of the table at once.
 *
 * Run only this class:   ./gradlew test --tests "*OrderTest*"
 */
class OrderTest {

    // Starter test - this one passes. Use it as a template.
    @Test
    void newOrderStartsInStatusNewWithoutRefund() {
        Order order = new Order();

        assertEquals(Status.NEW, order.getStatus());
        assertFalse(order.isRefundDue());
    }

    @Test
    void payingANewOrderMakesItPaid() {
        Order order = new Order();

        order.pay();

        assertEquals(Status.PAID, order.getStatus());
    }

    // TODO the remaining valid transitions

    // TODO invalid transitions - every one must throw IllegalStateException and leave the order unchanged
}
