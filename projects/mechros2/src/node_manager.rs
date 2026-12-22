// 🚀 Node Manager Module
//
// La parte ROS2 vive tras la feature `ros2` (r2r opcional): sin ella el
// crate compila y testea en cualquier máquina (CI sin ROS, Termux), en
// modo offline. Con `--features ros2` y ROS instalado se crea el nodo
// real. Es la arquitectura de la ejecución verde de agosto (9bdaa3f),
// adaptada a la API de r2r 0.9: `subscribe` devuelve un Stream (ya no
// hay `create_subscription` con callback) y el spin es del nodo
// (`Node::spin_once(&mut self, timeout)`), no del contexto.
use std::sync::Arc;
use std::collections::HashMap;
#[cfg(feature = "ros2")]
use r2r::QosProfile;
use serde_json;
use tracing::{info, debug, warn, error};
use crate::SystemState;

pub struct MechNodeManager {
    #[cfg(feature = "ros2")]
    ctx: r2r::Context,
    #[cfg(feature = "ros2")]
    node: Arc<tokio::sync::Mutex<r2r::Node>>,
    #[cfg(feature = "ros2")]
    publishers: HashMap<String, r2r::Publisher<r2r::std_msgs::msg::String>>,
    subscribers: HashMap<String, Arc<tokio::sync::Mutex<Vec<String>>>>,
}

impl MechNodeManager {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        info!("🔧 Inicializando Node Manager...");

        #[cfg(feature = "ros2")]
        {
            let ctx = r2r::Context::create()?;
            let node = r2r::Node::create(ctx.clone(), "mechros2_hub", "")?;

            let mut manager = Self {
                ctx,
                node: Arc::new(tokio::sync::Mutex::new(node)),
                publishers: HashMap::new(),
                subscribers: HashMap::new(),
            };

            manager.setup_default_topics().await?;

            // Sin spin, las suscripciones nunca reciben: tarea que
            // gira el nodo mientras viva el manager.
            let node = manager.node.clone();
            tokio::spawn(async move {
                loop {
                    node.lock().await.spin_once(std::time::Duration::from_millis(10));
                    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                }
            });

            info!("✅ Node Manager (ROS2) inicializado");
            Ok(manager)
        }

        #[cfg(not(feature = "ros2"))]
        {
            warn!("⚠️ ROS2 no habilitado en la compilación. Usando modo offline.");
            Ok(Self {
                subscribers: HashMap::new(),
            })
        }
    }

    #[cfg(feature = "ros2")]
    async fn setup_default_topics(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let mut node = self.node.lock().await;
        // Publisher para estado del sistema
        let state_pub = node.create_publisher::<r2r::std_msgs::msg::String>(
            "/mechros2/system_state",
            QosProfile::default()
        )?;
        self.publishers.insert("system_state".to_string(), state_pub);

        // Publisher para comandos
        let cmd_pub = node.create_publisher::<r2r::std_msgs::msg::String>(
            "/mechros2/commands",
            QosProfile::default()
        )?;
        self.publishers.insert("commands".to_string(), cmd_pub);

        // Publisher para telemetría
        let telemetry_pub = node.create_publisher::<r2r::std_msgs::msg::String>(
            "/mechros2/telemetry",
            QosProfile::default()
        )?;
        self.publishers.insert("telemetry".to_string(), telemetry_pub);

        // Subscriber para objetivos de navegación (Stream de r2r 0.9)
        let goal_buffer = Arc::new(tokio::sync::Mutex::new(Vec::new()));
        let mut goal_stream = node.subscribe::<r2r::std_msgs::msg::String>(
            "/mechros2/navigation_goals",
            QosProfile::default(),
        )?;
        self.subscribers.insert("navigation_goals".to_string(), goal_buffer.clone());
        tokio::spawn(async move {
            use futures::StreamExt;
            while let Some(msg) = goal_stream.next().await {
                let mut msgs = goal_buffer.lock().await;
                debug!("📨 Nuevo objetivo de navegación recibido: {}", msg.data);
                msgs.push(msg.data);
                if msgs.len() > 10 { msgs.remove(0); }
            }
        });

        // Subscriber para comandos remotos
        let remote_cmd_buffer = Arc::new(tokio::sync::Mutex::new(Vec::new()));
        let mut remote_cmd_stream = node.subscribe::<r2r::std_msgs::msg::String>(
            "/mechros2/remote_commands",
            QosProfile::default(),
        )?;
        self.subscribers.insert("remote_commands".to_string(), remote_cmd_buffer.clone());
        tokio::spawn(async move {
            use futures::StreamExt;
            while let Some(msg) = remote_cmd_stream.next().await {
                let mut msgs = remote_cmd_buffer.lock().await;
                debug!("🎮 Comando remoto recibido: {}", msg.data);
                msgs.push(msg.data);
                if msgs.len() > 5 { msgs.remove(0); }
            }
        });

        info!("📡 Topics configurados correctamente");
        Ok(())
    }

    pub async fn publish_system_state(&self, _state: &SystemState) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(feature = "ros2")]
        if let Some(publisher) = self.publishers.get("system_state") {
            let json_state = serde_json::to_string(_state)?;
            let msg = r2r::std_msgs::msg::String { data: json_state };
            publisher.publish(&msg)?;
            debug!("📊 Estado del sistema publicado");
        }
        Ok(())
    }

    pub async fn publish_telemetry(&self, _data: &str) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(feature = "ros2")]
        if let Some(publisher) = self.publishers.get("telemetry") {
            let msg = r2r::std_msgs::msg::String { data: _data.to_string() };
            publisher.publish(&msg)?;
            debug!("📈 Telemetría publicada");
        }
        Ok(())
    }

    pub async fn publish_command(&self, _command: &str) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(feature = "ros2")]
        if let Some(publisher) = self.publishers.get("commands") {
            let msg = r2r::std_msgs::msg::String { data: _command.to_string() };
            publisher.publish(&msg)?;
            debug!("🎯 Comando publicado: {}", _command);
        }
        Ok(())
    }

    pub async fn get_navigation_goals(&self) -> Vec<String> {
        if let Some(buffer) = self.subscribers.get("navigation_goals") {
            let msgs = buffer.lock().await;
            msgs.clone()
        } else {
            Vec::new()
        }
    }

    pub async fn get_remote_commands(&self) -> Vec<String> {
        if let Some(buffer) = self.subscribers.get("remote_commands") {
            let msgs = buffer.lock().await;
            msgs.clone()
        } else {
            Vec::new()
        }
    }

    #[cfg(feature = "ros2")]
    pub async fn create_custom_publisher<T>(&mut self, topic: &str) -> Result<(), Box<dyn std::error::Error>>
    where
        T: r2r::WrappedTypesupport,
    {
        let _publisher = self.node.lock().await.create_publisher::<T>(topic, QosProfile::default())?;
        info!("📡 Publisher personalizado creado para topic: {}", topic);
        Ok(())
    }

    pub async fn spin_once(&self) -> Result<(), Box<dyn std::error::Error>> {
        // En r2r 0.9 el spin es del nodo y no devuelve Result;
        // además ya gira en su tarea desde `new()`.
        #[cfg(feature = "ros2")]
        self.node.lock().await.spin_once(std::time::Duration::from_millis(10));
        Ok(())
    }

    pub fn get_node_info(&self) -> NodeInfo {
        NodeInfo {
            name: "mechros2_hub".to_string(),
            namespace: "".to_string(),
            #[cfg(feature = "ros2")]
            publishers_count: self.publishers.len(),
            #[cfg(not(feature = "ros2"))]
            publishers_count: 0,
            subscribers_count: self.subscribers.len(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct NodeInfo {
    pub name: String,
    pub namespace: String,
    pub publishers_count: usize,
    pub subscribers_count: usize,
}
