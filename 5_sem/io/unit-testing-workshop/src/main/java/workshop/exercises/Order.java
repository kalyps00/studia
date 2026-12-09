package workshop.exercises;

/**
 * EXERCISE 2 - see "Exercise 2: Order lifecycle" in README.html for the full specification.
 *
 * Test this class against the SPECIFICATION, not against what the code below does.
 * The implementation may contain bugs.
 */
public class Order {

    public enum Status {
        NEW,
        PAID,
        SHIPPED,
        DELIVERED,
        CANCELLED
    }

    private Status status = Status.NEW;
    private boolean refundDue = false;

    public Status getStatus() {
        return status;
    }

    public boolean isRefundDue() {
        return refundDue;
    }

    public void pay() {
        if (status != Status.NEW) {
            throw new IllegalStateException("cannot pay for an order in status " + status);
        }
        status = Status.PAID;
    }

    public void ship() {
        if (status != Status.PAID) {
            throw new IllegalStateException("cannot ship an order in status " + status);
        }
        status = Status.SHIPPED;
    }

    public void deliver() {
        if (status != Status.SHIPPED && status != Status.PAID) {
            throw new IllegalStateException("cannot deliver an order in status " + status);
        }
        status = Status.DELIVERED;
    }

    public void cancel() {
        if (status == Status.DELIVERED || status == Status.CANCELLED) {
            throw new IllegalStateException("cannot cancel an order in status " + status);
        }
        refundDue = status != Status.NEW;
        status = Status.CANCELLED;
    }
}
