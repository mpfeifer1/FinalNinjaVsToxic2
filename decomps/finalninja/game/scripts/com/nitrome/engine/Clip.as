package com.nitrome.engine
{
   import flash.display.Sprite;
   
   public class Clip
   {
      
      public var layer:int;
      
      public var force_field:Boolean = false;
      
      public var g:Game;
      
      public var init_x:int;
      
      public var init_y:int;
      
      public var encounter:Boolean = false;
      
      public var block:Boolean = false;
      
      public var map_x:int;
      
      public var mc:Sprite;
      
      public var tile_id:int;
      
      public var map_y:int;
      
      public function Clip(param1:Sprite, param2:Game)
      {
         super();
         this.mc = param1;
         this.g = param2;
      }
      
      public function remove() : void
      {
         this.mc.parent.removeChild(this.mc);
         this.g.scroller.map_array_layers[this.layer][this.map_y][this.map_x] = this.tile_id;
      }
   }
}

