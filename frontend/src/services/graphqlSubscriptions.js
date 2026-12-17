import { API_BASE_URL } from "../config";

const REMITTANCE_STATUS_CHANGED = `
  subscription RemittanceStatusChanged($remittanceId: ID) {
    remittanceStatusChanged(remittanceId: $remittanceId) {
      remittanceId
      status
      txHash
      updatedAt
    }
  }
`;

export function subscribeToRemittanceStatus(remittanceId, onData, onError) {
  const socketUrl = `${API_BASE_URL.replace(/^http/, "ws").replace(/\/api\/v1$/, "")}/graphql/ws`;
  const socket = new WebSocket(socketUrl, "graphql-transport-ws");
  let subscriptionId = null;

  socket.onopen = () => {
    socket.send(JSON.stringify({ type: "connection_init" }));
  };

  socket.onmessage = (event) => {
    let message;
    try {
      message = JSON.parse(event.data);
    } catch {
      return;
    }

    if (message.type === "connection_ack") {
      subscriptionId = crypto.randomUUID();
      socket.send(JSON.stringify({
        id: subscriptionId,
        type: "subscribe",
        payload: {
          query: REMITTANCE_STATUS_CHANGED,
          variables: remittanceId ? { remittanceId } : {},
        },
      }));
    } else if (message.type === "next" && message.payload?.data) {
      onData?.(message.payload.data.remittanceStatusChanged);
    } else if (message.type === "error" && onError) {
      onError(message.payload);
    }
  };

  socket.onerror = () => onError?.(new Error("GraphQL WebSocket connection failed"));

  return () => {
    if (socket.readyState === WebSocket.OPEN && subscriptionId) {
      socket.send(JSON.stringify({ type: "complete", id: subscriptionId }));
    }
    socket.close();
  };
}
