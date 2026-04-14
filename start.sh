#!/bin/bash
# Mock Chain Service Manager
# Usage: ./start.sh [command]
# Commands: start | stop | restart | status | build

NAME="mock-chain"
PORT=8545
BINARY_PATH="./target/release/blockchain-node"

# Colors
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m'

# Check if process is running
is_running() {
    if [ "$(uname)" = "Darwin" ]; then
        lsof -i:$PORT > /dev/null 2>&1
    elif [ "$(uname)" = "Linux" ]; then
        lsof -i:$PORT > /dev/null 2>&1
    else
        # Windows
        netstat -ano | grep -q ":$PORT "
    fi
}

# Get PID
get_pid() {
    if [ "$(uname)" = "Darwin" ]; then
        lsof -t -i:$PORT 2>/dev/null
    elif [ "$(uname)" = "Linux" ]; then
        lsof -t -i:$PORT 2>/dev/null
    else
        # Windows
        for pid in $(netstat -ano | grep ":$PORT " | awk '{print $5}'); do
            echo $pid
        done
    fi
}

# Build the project
build() {
    echo -e "${YELLOW}Building $NAME...${NC}"
    cargo build --release
    if [ $? -eq 0 ]; then
        echo -e "${GREEN}Build successful!${NC}"
    else
        echo -e "${RED}Build failed!${NC}"
        exit 1
    fi
}

# Start the service
start() {
    if is_running; then
        echo -e "${YELLOW}$NAME is already running on port $PORT${NC}"
        return
    fi

    echo -e "${YELLOW}Starting $NAME...${NC}"

    # Build if binary doesn't exist
    if [ ! -f "$BINARY_PATH" ]; then
        build
    fi

    # Start in background
    if [ "$(uname)" = "Windows" ]; then
        start /b ""$BINARY_PATH""
    else
        nohup "$BINARY_PATH" > /dev/null 2>&1 &
    fi

    # Wait a bit and check
    sleep 2
    if is_running; then
        echo -e "${GREEN}$NAME started successfully!${NC}"
    else
        echo -e "${RED}Failed to start $NAME${NC}"
        exit 1
    fi
}

# Stop the service
stop() {
    if ! is_running; then
        echo -e "${YELLOW}$NAME is not running${NC}"
        return
    fi

    echo -e "${YELLOW}Stopping $NAME...${NC}"

    PID=$(get_pid)
    if [ -n "$PID" ]; then
        kill $PID 2>/dev/null
        sleep 1

        # Force kill if still running
        if is_running; then
            kill -9 $PID 2>/dev/null
        fi
    fi

    if ! is_running; then
        echo -e "${GREEN}$NAME stopped successfully${NC}"
    else
        echo -e "${RED}Failed to stop $NAME${NC}"
        exit 1
    fi
}

# Restart the service
restart() {
    echo -e "${YELLOW}Restarting $NAME...${NC}"
    stop
    sleep 1
    start
}

# Check status
status() {
    if is_running; then
        PID=$(get_pid)
        echo -e "${GREEN}$NAME is running (PID: $PID)${NC} on port $PORT"
    else
        echo -e "${RED}$NAME is not running${NC}"
    fi
}

# Main
case "$1" in
    start)
        start
        ;;
    stop)
        stop
        ;;
    restart)
        restart
        ;;
    status)
        status
        ;;
    build)
        build
        ;;
    *)
        echo "Usage: $0 {start|stop|restart|status|build}"
        exit 1
        ;;
esac

exit 0
