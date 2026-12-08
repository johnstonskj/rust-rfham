#![allow(rustdoc::private_doc_tests)]
// ------------------------------------------------------------------------------------------------
// Macros for CI-V Protocol Implementations
// ------------------------------------------------------------------------------------------------

///
/// ```rust
/// define_civ_command!(
///     "doc string" => CommandType {
///         "field doc string" field_name: field_type,
///     }
/// );
/// define_civ_command!(
///     "doc string" => CommandType { state }
/// );
/// define_command!(
///     "doc string" => CommandType
/// );
/// ```
///
/// * `"doc string"` is a documentation string that will be applied to the command structure.
/// * `CommandType` is the name of the command structure that will implement the `Command` trait.
/// * `"field doc string"` is an optional documentation string that will be applied to the command
///   structure field.
/// * `field_name` is the name of the command structure field.
/// * `field_type` is the type of the command structure field.
/// * `{ state }` is a shorthand for commands that have a single boolean field named `on`, which
///   represents the On/Off state.
///
#[allow(unused)]
macro_rules! define_civ_command {
    (
        $doc_str:literal => $cmd_type:ident $( {
            $( $( $field_doc:literal )? $field:ident : $type:ty ),+
        } )?
    ) => {
        #[doc = $doc_str]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub struct $cmd_type {
            #[doc = "Address message is being sent to (protocol-level requirement)."]
            pub to_address: $crate::protocol::civ::BusAddress,
            #[doc = "Address message is being sent from (protocol-level requirement)."]
            pub from_address: $crate::protocol::civ::BusAddress,
            $( $(
                $(
                    #[doc = $field_doc]
                )?
                pub $field: $type
            ),+ )?
        }
    };
    (
        $doc_str:literal => $cmd_type:ident { state }
    ) => {
        define_command!($doc_str => $cmd_type {
            "Represents the On/Off state." on: bool
        });
    };
}

// ------------------------------------------------------------------------------------------------

///
/// ```text
/// impl_civ_command!(
///     impl_type '=>'
///     id_byte ( ':' subid_byte )?
///     ( 'with' arg_bytes_fn )?
/// )
/// ```
///
/// * `id_byte: u8`
/// * `subid_byte: u8`
/// * `arg_bytes_fn: fn(&self) -> Result<Option<Vec<u8>>, RigError>`
///
#[allow(unused)]
macro_rules! impl_civ_command {
    ($type:ident => $id:literal $( : $sub:literal )? with Some $arg_fn:expr) => {
        impl_civ_command!($type => $id $( : $sub )? with |arg|{
            Ok(Some($arg_fn(arg)))
        });
    };
    ($type:ident => $id:literal $( : $sub:literal )? with $arg_fn:expr) => {
        impl $crate::protocol::Command for $type {
            impl_civ_command!($type);
            impl_civ_command!(@id $id $( : $sub )?);

            fn argument_bytes(&self) -> Result<Option<Vec<u8>>, $crate::error::RigError> {
                $arg_fn(self)
            }
        }

        impl_civ_command!(@constructors $type);
    };
    ($type:ident => $id:literal $( : $sub:literal )?) => {
        impl $crate::protocol::Command for $type {
            impl_civ_command!($type);
            impl_civ_command!(@id $id $( : $sub )?);
        }

        impl_civ_command!(@constructors $type);
    };
    ($type:ident) => {
        fn to_message(&self) -> Result<$crate::transport::message::Message, $crate::error::RigError> {
            Ok(std::iter::once(self.to_address.into())
                .chain(std::iter::once(self.from_address.into()))
                .chain(self.command_id().iter().copied())
                .chain(self.argument_bytes()?.unwrap_or_default().iter().copied())
                .collect::<Vec<_>>()
                .into())
        }
    };
    (@id $id:literal $( : $sub:literal )? ) => {
            fn command_id(&self) -> &[u8] {
                &[$id $(, $sub)? ]
            }
   };
   (@constructors $type:ident) => {
        impl $crate::protocol::civ::CivCommand for $type {
            fn send_to(address: $crate::protocol::civ::BusAddress) -> Self {
                Self {
                    to_address: address,
                    from_address: $crate::protocol::civ::BusAddress::controller(),
                    ..Self::default()
                }
            }

            fn broadcast() -> Self {
                Self::send_to($crate::protocol::civ::BusAddress::broadcast())
            }

            fn send_to_address(&self) -> $crate::protocol::civ::BusAddress {
                self.to_address
            }

            fn send_from_address(&self) -> $crate::protocol::civ::BusAddress {
                self.from_address
            }

            fn set_send_from_address(&mut self, address: $crate::protocol::civ::BusAddress) {
                self.from_address = address;
            }
        }
   };
}

#[macro_export]
macro_rules! impl_civ_command_with_response {
    (
        $type:ident => $len:literal, $parse_fn:expr => $response_type:ty
    ) => {
        impl $crate::protocol::CommandWithResponse for $type {
            type Response = $response_type;

            fn expected_response_length(&self) -> usize {
                $len
            }

            fn parse_response_message(
                &self,
                message: &$crate::transport::Message,
            ) -> Result<$crate::protocol::Response<Self::Response>, $crate::error::RigError> {
                let response = $crate::protocol::civ::common::validate_response(
                    message.as_bytes(),
                    <Self as $crate::protocol::Command>::command_id(self),
                )?;
                $parse_fn(response)
            }
        }
    };
    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    (
        $type:ident => try_from $len:literal $inner:ty
    ) => {
        impl $crate::protocol::CommandWithResponse for $type {
            type Response = $inner;

            fn expected_response_length(&self) -> usize {
                $len
            }

            fn parse_response_message(
                &self,
                message: &$crate::transport::Message,
            ) -> Result<$crate::protocol::Response<Self::Response>, $crate::error::RigError> {
                let response = $crate::protocol::civ::common::validate_response(
                    message.as_bytes(),
                    <Self as $crate::protocol::Command>::command_id(self),
                )?;
                Ok(
                    $crate::protocol::Response::Reply(
                        <$inner as ::std::convert::TryFrom<&[u8]>>::try_from(response)?
                    )
                )
            }
        }
    };
    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    (
        $type:ident => try_from enum $inner:ty
    ) => {
        impl $crate::protocol::CommandWithResponse for $type {
            type Response = $inner;

            fn expected_response_length(&self) -> usize {
                1
            }

            fn parse_response_message(
                &self,
                message: &$crate::transport::Message,
            ) -> Result<$crate::protocol::Response<Self::Response>, $crate::error::RigError> {
                if self.expected_response_length() != 1 {
                    Err($crate::error::invalid_response_length(
                        1,
                        self.expected_response_length(),
                    ))
                } else {
                    let response = $crate::protocol::civ::common::validate_response(
                        message.as_bytes(),
                        <Self as $crate::protocol::Command>::command_id(self),
                        self.expected_response_length(),
                    )?;
                    Ok($crate::protocol::Response::Reply(<$inner>::from_repr(response[0]).ok_or_else(|| {
                        $crate::error::enum_parse(format!("{:02X?}", response), stringify!($inner))
                    })?))
                }
            }
        }
    };
}
