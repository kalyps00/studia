package workshop.exercises;

/**
 * EXERCISE 3 - see "Exercise 3: Discounts" in README.html for the full specification.
 *
 * Test this class against the SPECIFICATION, not against what the code below does.
 * The implementation may contain bugs.
 */
public class DiscountCalculator {

    public static final int LOYALTY_DISCOUNT_PERCENT = 10;
    public static final int LARGE_ORDER_DISCOUNT_PERCENT = 5;
    public static final int LARGE_ORDER_THRESHOLD_CENTS = 20000;
    public static final int COUPON_VALUE_CENTS = 1500;

    /**
     * @param orderTotalCents order value before any discount, in cents
     * @param loyaltyMember   true if the customer is a member of the loyalty programme
     * @param hasCoupon       true if the customer entered a valid coupon code
     * @return the price to pay, in cents
     */
    public int finalPriceCents(int orderTotalCents, boolean loyaltyMember, boolean hasCoupon) {
        if (orderTotalCents < 0) {
            throw new IllegalArgumentException("order total must not be negative");
        }

        int percent = 0;
        if (loyaltyMember) {
            percent = percent + LOYALTY_DISCOUNT_PERCENT;
        }
        if (orderTotalCents >= LARGE_ORDER_THRESHOLD_CENTS) {
            percent = percent + LARGE_ORDER_DISCOUNT_PERCENT;
        }

        int discount = orderTotalCents * percent / 100;
        if (hasCoupon) {
            discount = COUPON_VALUE_CENTS;
        }

        return orderTotalCents - discount;
    }
}
