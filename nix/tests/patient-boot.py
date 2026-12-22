def boot(machine):
    """Under TCG a whole appliance can take longer than the driver's one
    five-minute wait for its shell; one that never boots still fails."""
    machine.start()
    for attempt in range(4):
        try:
            machine.connect()
            return
        except RuntimeError as error:
            print(f"{machine.name}: no shell yet (try {attempt + 1}): {error}")
    raise RuntimeError(f"{machine.name} never gave a shell")


