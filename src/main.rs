
use rumqttc::{MqttOptions, Client, QoS, Event, Packet};
use std::time::Duration;

fn main() {
    // MQTT broker settings
    let mut mqttoptions = MqttOptions::new("mqtt_sub", "localhost", 1883);
    mqttoptions.set_keep_alive(Duration::from_secs(60));

    let (client, mut connection) = Client::new(mqttoptions, 10);

    // Subscribe to the topics
    let topics = vec![
        "sensors/temperature",
        "sensors/humidity",
        "sensors/pressure",
    ];
    for topic in &topics {
        client.subscribe(topic.to_string(), QoS::AtLeastOnce).unwrap();
    }

    println!("Subscribed to topics. Waiting for messages...");
   
    loop {
        println!("Listening for incoming messages...");
        for notification in connection.iter() {
            if let Ok(Event::Incoming(Packet::Publish(publish))) = notification {
                let topic = publish.topic;
                let payload = String::from_utf8_lossy(&publish.payload);
                println!("Received on {}: {}", topic, payload);
            }
        }
    }
}
