package com.nitrome.engine
{
   import com.nitrome.engine_specific.TileMaker;
   import flash.display.Graphics;
   import flash.display.Sprite;
   
   public class Scroller
   {
      
      public static const BLOCK_LAYER:int = 2;
      
      public static const ENCOUNTER_LAYER:int = 3;
      
      public var map_rows_layers:Array;
      
      public var tile_layers_behind:Array;
      
      public var scroll_y:Boolean;
      
      public var stage_height:int;
      
      public var current_layer:int;
      
      public var tiles:Sprite;
      
      public var scroll_x:Boolean;
      
      public var scroll_bottomright_x:int;
      
      public var scroll_bottomright_y:int;
      
      public var tiles_height:int;
      
      public var signage:Array;
      
      public var border_x:Array;
      
      public var border_y:Array;
      
      public var height:int;
      
      public var SCALE:Number;
      
      public var map_rows_index:Array;
      
      public var master_layer:int;
      
      public var map_array:Array;
      
      public var tiles_width:int;
      
      public var layers:int;
      
      public var stage_width:int;
      
      public var width:int;
      
      public var map_cols_index:Array;
      
      public var scale:Number;
      
      public var last_stage_y:int;
      
      public var map_rows_index_layers:Array;
      
      public var last_stage_x:int;
      
      public var update_layer:Array;
      
      public var map_rows:Array;
      
      public var tile_holder:Sprite;
      
      public var scroll_topleft_x:int;
      
      public var scroll_topleft_y:int;
      
      public var map_rect:Rect;
      
      public var map_array_layers:Array;
      
      public var tile_maker:TileMaker;
      
      public var map_cols_index_layers:Array;
      
      public var tile_layers:Array;
      
      public var stage:Sprite;
      
      public function Scroller(param1:Game, param2:Sprite, param3:Sprite, param4:Number, param5:int, param6:int, param7:int, param8:int)
      {
         super();
         this.stage = param2;
         this.tile_holder = param3;
         this.scale = param4;
         this.SCALE = 1 / param4;
         this.width = param5;
         this.height = param6;
         this.stage_width = param7;
         this.stage_height = param8;
         this.tile_maker = new TileMaker(param1,this);
         this.scroll_x = true;
         this.scroll_y = true;
         this.border_x = new Array(1,1,3,3,1);
         this.border_y = new Array(1,1,3,3,1);
         this.tiles_width = Math.ceil(param7 / param4);
         this.tiles_height = Math.ceil(param8 / param4);
         this.tile_layers = new Array();
         this.tile_layers_behind = new Array();
         this.map_array_layers = new Array();
         this.map_rows_layers = new Array();
         this.map_rows_index_layers = new Array();
         this.map_cols_index_layers = new Array();
         this.update_layer = new Array();
         this.current_layer = 0;
         this.layers = 0;
         this.master_layer = BLOCK_LAYER;
         this.scroll_topleft_x = 0;
         this.scroll_topleft_y = 0;
         this.scroll_bottomright_x = 0;
         this.scroll_bottomright_y = 0;
         this.map_rect = new Rect(0,0,param5 * param4,param6 * param4);
      }
      
      public function changeLayer(param1:int) : void
      {
         this.tiles = this.tile_layers[param1];
         this.map_array = this.map_array_layers[param1];
         this.map_rows = this.map_rows_layers[param1];
         this.map_rows_index = this.map_rows_index_layers[param1];
         this.map_cols_index = this.map_cols_index_layers[param1];
         this.current_layer = param1;
      }
      
      protected function pushRow(param1:int) : void
      {
         this.map_rows.push(new Array());
         this.map_rows_index.push(param1);
         var _loc2_:int = 0;
         while(_loc2_ < this.map_cols_index.length)
         {
            this.map_rows[this.map_rows.length - 1].push(this.tile_maker.mapElement(_loc2_ + this.map_cols_index[0],param1));
            _loc2_++;
         }
      }
      
      protected function pushCol(param1:Number) : void
      {
         this.map_cols_index.push(param1);
         var _loc2_:int = 0;
         while(_loc2_ < this.map_rows_index.length)
         {
            this.map_rows[_loc2_].push(this.tile_maker.mapElement(param1,_loc2_ + this.map_rows_index[0]));
            _loc2_++;
         }
      }
      
      protected function popCol() : void
      {
         var _loc1_:int = 0;
         while(_loc1_ < this.map_rows_index.length)
         {
            if(this.map_rows[_loc1_][this.map_cols_index.length - 1] != null)
            {
               this.map_rows[_loc1_][this.map_cols_index.length - 1].remove();
            }
            this.map_rows[_loc1_].pop();
            _loc1_++;
         }
         this.map_cols_index.pop();
      }
      
      public function addTileLayer(param1:Sprite) : *
      {
         this.tile_layers.push(param1);
      }
      
      protected function shiftCol() : void
      {
         var _loc1_:int = 0;
         while(_loc1_ < this.map_rows_index.length)
         {
            if(this.map_rows[_loc1_][0] != null)
            {
               this.map_rows[_loc1_][0].remove();
            }
            this.map_rows[_loc1_].shift();
            _loc1_++;
         }
         this.map_cols_index.shift();
      }
      
      public function addLayer(param1:Array) : void
      {
         var _loc2_:Sprite = null;
         if(this.tile_layers.length == this.layers)
         {
            _loc2_ = new Sprite();
            this.tile_holder.addChild(_loc2_);
            this.tile_layers.push(_loc2_);
         }
         this.map_array_layers.push(param1);
         this.map_rows_layers.push(new Array());
         this.map_rows_index_layers.push(new Array());
         this.map_cols_index_layers.push(new Array());
         this.update_layer.push(true);
         ++this.layers;
      }
      
      public function intersects(param1:Rect) : Boolean
      {
         return !(this.scroll_topleft_x > param1.x + (param1.width - 1) || this.scroll_bottomright_x - 1 < param1.x || this.scroll_topleft_y > param1.y + (param1.height - 1) || this.scroll_bottomright_y - 1 < param1.y);
      }
      
      protected function unshiftCol(param1:Number) : void
      {
         this.map_cols_index.unshift(param1);
         var _loc2_:int = 0;
         while(_loc2_ < this.map_rows_index.length)
         {
            this.map_rows[_loc2_].unshift(this.tile_maker.mapElement(param1,_loc2_ + this.map_rows_index[0]));
            _loc2_++;
         }
      }
      
      public function setLayerUpdate(param1:int, param2:Boolean) : void
      {
         this.update_layer[param1] = param2;
      }
      
      public function contains(param1:Number, param2:Number) : Boolean
      {
         return param1 < this.scroll_bottomright_x - 1 && param1 >= this.scroll_topleft_x && param2 < this.scroll_bottomright_y - 1 && param2 >= this.scroll_topleft_y;
      }
      
      protected function popRow() : void
      {
         var _loc1_:int = 0;
         while(_loc1_ < this.map_cols_index.length)
         {
            if(this.map_rows[this.map_rows.length - 1][_loc1_] != null)
            {
               this.map_rows[this.map_rows.length - 1][_loc1_].remove();
            }
            _loc1_++;
         }
         this.map_rows.pop();
         this.map_rows_index.pop();
      }
      
      public function debug(param1:Graphics) : void
      {
         param1.moveTo(this.scroll_topleft_x,this.scroll_topleft_y);
         param1.lineTo(this.scroll_bottomright_x,this.scroll_topleft_y);
         param1.lineTo(this.scroll_bottomright_x,this.scroll_bottomright_y);
         param1.lineTo(this.scroll_topleft_x,this.scroll_bottomright_y);
         param1.lineTo(this.scroll_topleft_x,this.scroll_topleft_y);
         param1.moveTo(-this.stage.x,-this.stage.y);
         param1.lineTo(-this.stage.x + this.stage_width,-this.stage.y);
         param1.lineTo(-this.stage.x + this.stage_width,-this.stage.y + this.stage_height);
         param1.lineTo(-this.stage.x,-this.stage.y + this.stage_height);
         param1.lineTo(-this.stage.x,-this.stage.y);
      }
      
      protected function unshiftRow(param1:int) : void
      {
         this.map_rows.unshift(new Array());
         this.map_rows_index.unshift(param1);
         var _loc2_:int = 0;
         while(_loc2_ < this.map_cols_index.length)
         {
            this.map_rows[0].push(this.tile_maker.mapElement(_loc2_ + this.map_cols_index[0],param1));
            _loc2_++;
         }
      }
      
      public function removeTile(param1:int, param2:int, param3:int) : void
      {
         this.map_array_layers[param1][param3][param2] = 0;
      }
      
      public function clipManager() : void
      {
         var _loc3_:* = 0;
         var _loc1_:int = this.stage.x * this.SCALE >> 0;
         var _loc2_:int = this.stage.y * this.SCALE >> 0;
         var _loc4_:int = 0;
         while(_loc4_ < this.layers)
         {
            this.changeLayer(_loc4_);
            if(this.update_layer[_loc4_])
            {
               if(this.scroll_x)
               {
                  if(-_loc1_ > this.last_stage_x)
                  {
                     if(this.map_cols_index[0] > 0 && this.map_cols_index[0] > -_loc1_ - this.border_x[_loc4_])
                     {
                        _loc3_ = int(this.map_cols_index[0] - (-_loc1_ - this.border_x[_loc4_]));
                        while(_loc3_ > 0)
                        {
                           this.unshiftCol(this.map_cols_index[0] - 1);
                           if(_loc4_ == this.master_layer)
                           {
                              this.scroll_topleft_x -= this.scale;
                           }
                           _loc3_--;
                           if(this.map_cols_index[0] == 0)
                           {
                              break;
                           }
                        }
                     }
                     if(this.map_cols_index[this.map_cols_index.length - 1] > -_loc1_ + this.tiles_width + this.border_x[_loc4_])
                     {
                        _loc3_ = int(this.map_cols_index[this.map_cols_index.length - 1] - (-_loc1_ + this.tiles_width + this.border_x[_loc4_]));
                        while(_loc3_ > 0)
                        {
                           this.popCol();
                           if(_loc4_ == this.master_layer)
                           {
                              this.scroll_bottomright_x -= this.scale;
                           }
                           _loc3_--;
                        }
                     }
                  }
                  if(_loc1_ < this.last_stage_x)
                  {
                     if(this.map_cols_index[this.map_cols_index.length - 1] < this.width - 1 && this.map_cols_index[this.map_cols_index.length - 1] < -_loc1_ + this.tiles_width + this.border_x[_loc4_])
                     {
                        _loc3_ = int(-_loc1_ + this.tiles_width + this.border_x[_loc4_] - this.map_cols_index[this.map_cols_index.length - 1]);
                        while(_loc3_ > 0)
                        {
                           this.pushCol(this.map_cols_index[this.map_cols_index.length - 1] + 1);
                           if(_loc4_ == this.master_layer)
                           {
                              this.scroll_bottomright_x += this.scale;
                           }
                           _loc3_--;
                           if(this.map_cols_index[this.map_cols_index.length - 1] == this.width - 1)
                           {
                              break;
                           }
                        }
                     }
                     if(this.map_cols_index[0] < -_loc1_ - this.border_x[_loc4_])
                     {
                        _loc3_ = int(-_loc1_ - this.border_x[_loc4_] - this.map_cols_index[0]);
                        while(_loc3_ > 0)
                        {
                           this.shiftCol();
                           if(_loc4_ == this.master_layer)
                           {
                              this.scroll_topleft_x += this.scale;
                           }
                           _loc3_--;
                        }
                     }
                  }
               }
               if(this.scroll_y)
               {
                  if(_loc2_ > this.last_stage_y)
                  {
                     if(this.map_rows_index[0] > 0 && this.map_rows_index[0] > -_loc2_ - this.border_y[_loc4_])
                     {
                        _loc3_ = int(this.map_rows_index[0] - (-_loc2_ - this.border_y[_loc4_]));
                        while(_loc3_ > 0)
                        {
                           this.unshiftRow(this.map_rows_index[0] - 1);
                           if(_loc4_ == this.master_layer)
                           {
                              this.scroll_topleft_y -= this.scale;
                           }
                           _loc3_--;
                           if(this.map_rows_index[0] == 0)
                           {
                              break;
                           }
                        }
                     }
                     if(this.map_rows_index[this.map_rows_index.length - 1] > -_loc2_ + this.tiles_height + this.border_y[_loc4_])
                     {
                        _loc3_ = int(this.map_rows_index[this.map_rows_index.length - 1] - (-_loc2_ + this.tiles_height + this.border_y[_loc4_]));
                        while(_loc3_ > 0)
                        {
                           this.popRow();
                           if(_loc4_ == this.master_layer)
                           {
                              this.scroll_bottomright_y -= this.scale;
                           }
                           _loc3_--;
                        }
                     }
                  }
                  if(_loc2_ < this.last_stage_y)
                  {
                     if(this.map_rows_index[this.map_rows_index.length - 1] < this.height - 1 && this.map_rows_index[this.map_rows_index.length - 1] < -_loc2_ + this.tiles_height + this.border_y[_loc4_])
                     {
                        _loc3_ = int(-_loc2_ + this.tiles_height + this.border_y[_loc4_] - this.map_rows_index[this.map_rows_index.length - 1]);
                        while(_loc3_ > 0)
                        {
                           this.pushRow(this.map_rows_index[this.map_rows_index.length - 1] + 1);
                           if(_loc4_ == this.master_layer)
                           {
                              this.scroll_bottomright_y += this.scale;
                           }
                           _loc3_--;
                           if(this.map_rows_index[this.map_rows_index.length - 1] == this.height - 1)
                           {
                              break;
                           }
                        }
                     }
                     if(this.map_rows_index[0] < -_loc2_ - this.border_y[_loc4_])
                     {
                        _loc3_ = int(-_loc2_ - this.border_y[_loc4_] - this.map_rows_index[0]);
                        while(_loc3_ > 0)
                        {
                           this.shiftRow();
                           if(_loc4_ == this.master_layer)
                           {
                              this.scroll_topleft_y += this.scale;
                           }
                           _loc3_--;
                        }
                     }
                  }
               }
            }
            _loc4_++;
         }
         this.last_stage_x = _loc1_;
         this.last_stage_y = _loc2_;
      }
      
      public function setSignage(param1:Array) : void
      {
         this.signage = param1;
      }
      
      public function addTile(param1:int, param2:int, param3:int, param4:int) : void
      {
         this.map_array_layers[param1][param3][param2] = param4;
      }
      
      public function reset() : void
      {
         this.last_stage_x = this.stage.x * this.SCALE >> 0;
         this.last_stage_y = this.stage.y * this.SCALE >> 0;
      }
      
      public function rezBeginning(param1:int, param2:int) : void
      {
         var _loc9_:int = 0;
         var _loc10_:int = 0;
         this.map_rows_index = new Array();
         this.map_cols_index = new Array();
         this.map_rows = new Array();
         var _loc3_:* = Math.round(this.tiles_width * 0.5);
         var _loc4_:* = Math.round(this.tiles_height * 0.5);
         this.stage.x = -((param1 - _loc3_) * this.scale);
         this.stage.y = -((param2 - _loc4_) * this.scale);
         this.last_stage_x = this.stage.x / this.scale >> 0;
         this.last_stage_y = this.stage.y / this.scale >> 0;
         var _loc5_:* = param1 - _loc3_ - this.border_x[this.master_layer] * 2;
         var _loc6_:* = param2 - _loc4_ - this.border_y[this.master_layer] * 2;
         var _loc7_:* = _loc5_ + this.tiles_width + this.border_x[this.master_layer] * 4;
         var _loc8_:* = _loc6_ + this.tiles_height + this.border_y[this.master_layer] * 4;
         if(_loc5_ < 0)
         {
            _loc5_ = 0;
         }
         if(_loc6_ < 0)
         {
            _loc6_ = 0;
         }
         if(_loc7_ > this.width)
         {
            _loc7_ = this.width;
         }
         if(_loc8_ > this.height)
         {
            _loc8_ = this.height;
         }
         this.scroll_topleft_x = _loc5_ * this.scale;
         this.scroll_topleft_y = _loc6_ * this.scale;
         this.scroll_bottomright_x = _loc7_ * this.scale;
         this.scroll_bottomright_y = _loc8_ * this.scale;
         var _loc11_:int = 0;
         while(_loc11_ < this.layers)
         {
            this.changeLayer(_loc11_);
            if(this.update_layer[_loc11_])
            {
               _loc9_ = _loc5_;
               while(_loc9_ < _loc7_)
               {
                  this.map_cols_index.push(_loc9_);
                  _loc9_++;
               }
               _loc10_ = _loc6_;
               while(_loc10_ < _loc8_)
               {
                  this.pushRow(_loc10_);
                  _loc10_++;
               }
            }
            _loc11_++;
         }
      }
      
      protected function shiftRow() : void
      {
         var _loc1_:int = 0;
         while(_loc1_ < this.map_cols_index.length)
         {
            if(this.map_rows[0][_loc1_] != null)
            {
               this.map_rows[0][_loc1_].remove();
            }
            _loc1_++;
         }
         this.map_rows.shift();
         this.map_rows_index.shift();
      }
   }
}

