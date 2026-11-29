package com.nitrome.engine_specific
{
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.Rect;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   
   public class TargetCoin extends Encounter
   {
      
      public static var collecting:Boolean = false;
      
      public var collision_rect:Rect;
      
      public function TargetCoin(param1:Sprite, param2:Game)
      {
         super(param1,param2,false);
         param1.visible = false;
         this.collision_rect = new Rect(param1.x + 15,param1.y + 36,35,28);
      }
      
      public function setVisible() : *
      {
         mc.visible = collecting;
      }
      
      override public function intersects(param1:Rect) : Boolean
      {
         return mc.visible && this.collision_rect.intersects(param1);
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         this.collect();
      }
      
      private function collect() : *
      {
         var _loc1_:MovieClip = new CoinFadeMC();
         NitromeGame.sound_manager.playSound("coins");
         _loc1_.x = mc.x;
         _loc1_.y = mc.y;
         g.star_holder.addChild(_loc1_);
         mc.visible = false;
      }
      
      override public function resolveWeaponCollision(param1:Star) : void
      {
         this.collect();
      }
      
      public function kill() : void
      {
         if(!active)
         {
            return;
         }
         g.scroller.map_array_layers[layer][map_y][map_x] = 0;
         active = false;
      }
      
      override public function contains(param1:Number, param2:Number) : Boolean
      {
         return mc.visible && this.collision_rect.contains(param1,param2);
      }
   }
}

