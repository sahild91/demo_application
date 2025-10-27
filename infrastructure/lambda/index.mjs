import https from "https";
import http from "http";

console.log("Loading function");

// Handler lambda function
export const handler = async function (event, context) {
  console.log("Received event:", JSON.stringify(event, null, 2));

  const payload = JSON.stringify({
    start_timestamp: event.start_timestamp,
    capture_timestamp: event.capture_timestamp,
    capture_uuid: event.capture_uuid,
    capture_packet_index: event.capture_packet_index,
    capture_packet_length: event.capture_packet_length,
    capture_packet: event.capture_packet,
    additional_info: event.additional_info,
    total_data_length: event.total_data_length,
    dtype: event.dtype,
    dsize: event.dsize,
  });
  let token = event.bearer_token;
  let token2 = event.bearer_token_2;

  const httpsOptions = {
    hostname: "dev.iot.etherwhere.com",
    port: 443,
    path: "/api/v1/mqtt",
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "Content-Length": Buffer.byteLength(payload),
      Authorization: `Bearer ${token}`,
    },
  };

  const httpOptions = {
    hostname: "35.167.86.121",
    port: 80,
    path: "/api/v1/mqtt",
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "Content-Length": Buffer.byteLength(payload),
      Authorization: `Bearer ${token2 ? token2 : token}`,
    },
  };

  const sendRequest = (options, protocol) => {
    return new Promise((resolve, reject) => {
      const req = protocol.request(options, (res) => {
        let responseData = "";

        res.on("data", (chunk) => {
          responseData += chunk;
        });

        res.on("end", () => {
          console.log(`Response from ${options.hostname}:`, responseData);
          resolve({ hostname: options.hostname, response: responseData });
        });
      });

      req.on("error", (error) => {
        console.error(
          `Error sending data to ${options.hostname}:`,
          error.message
        );
        reject({ hostname: options.hostname, error: error.message });
      });

      req.write(payload);
      req.end();
    });
  };

  try {
    const [httpsResponse, httpResponse] = await Promise.all([
      sendRequest(httpsOptions, https),
      sendRequest(httpOptions, http),
    ]);

    return {
      message: "Data sent to both URLs successfully",
      responses: { httpsResponse, httpResponse },
    };
  } catch (error) {
    return {
      message: "Failed to send data to one or both URLs",
      error,
    };
  }
};
