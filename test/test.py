import json
import uuid
import time
from datetime import datetime
from AWSIoTPythonSDK.MQTTLib import AWSIoTMQTTClient

# Configuration
client_id = "etherwhere-nav"
host = "a12yercmmf2e82-ats.iot.us-west-2.amazonaws.com"
port = 8883
topic = "etherwhere/1/couldnav"

key_path = "../infrastructure/cert/aws/a5f426c48713f89fb8127070441a0fd24f3e5de3f16e97e76a3e887417b55b11-private.pem.key"
cert_path = "../infrastructure/cert/aws/a5f426c48713f89fb8127070441a0fd24f3e5de3f16e97e76a3e887417b55b11-certificate.pem.crt"
ca_path = "../infrastructure/cert/aws/AmazonRootCA1.pem"

# Create MQTT client
device = AWSIoTMQTTClient(client_id)
device.configureEndpoint(host, port)
device.configureCredentials(ca_path, key_path, cert_path)

# Configure client connection settings
device.configureAutoReconnectBackoffTime(1, 32, 20)
device.configureOfflinePublishQueueing(-1)  # Infinite queueing
device.configureDrainingFrequency(2)  # Draining: 2 Hz
device.configureConnectDisconnectTimeout(10)
device.configureMQTTOperationTimeout(5)

# Generate the ISO date-time format
def get_formatted_datetime():
    return datetime.utcnow().isoformat()

# Get the current UUID of the device
def get_capture_ref():
    return str(uuid.uuid4())

# Send data to AWS IoT Core
def send_data():
    telemetry_data = {
    "start_timestamp": "2023-10-02T12:00:00Z",
    "capture_timestamp": "2023-10-02T12:01:00Z",
    "capture_uuid": "123e4567-e89b-12d3-a456-466147401",
    "capture_packet_index": 0,
    "capture_packet_length": 5,
    "capture_packet": "test1",
    "total_data_length": 5,
    "dtype":"uint8",
    "dsize":9,
    "bearer_token":"eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJyb2xlX2lkIjoyLCJzZXNzaW9uX3Rva2VuIjoicjI2cjJ3ZHZObFhmNkVpTXd4TG9yQlhScXVDRFlrQmoyQVFzQWMwRnpnMW9tZW1BSEQwM29SN3hvTUJFZ0xYWnoxa0lKeWZuelNQOVBiYVdvQ2txeFFVRmxSdGduemxnWXA1M1RsSThhQTRYcGRFeHdndEQ1ZnNUVEc2TlpFOEgiLCJzZXNzaW9uX2lkIjo0LCJ1c2VyX2lkIjozLCJjbGllbnRfaWQiOjIsImlhdCI6MTc0MTE4NzUzMn0.tcTHGXvzjDVQs088ooyv2CLzj5khuElbqQ83oySwfoo"
    }
    print("Sending data to AWS IoT Core:", telemetry_data)
    device.publish(topic, json.dumps(telemetry_data), 1)

# Callback for received messages
def message_callback(client, userdata, message):
    print(f"Message received on topic {message.topic}: {message.payload.decode()}")

# Connect to AWS IoT Core
device.connect()
device.subscribe(topic, 1, message_callback)
print("Connected to AWS IoT Core")

# Periodically send data
try:
    while True:
        send_data()
        time.sleep(3)
except KeyboardInterrupt:
    print("Disconnecting...")
    device.disconnect()
