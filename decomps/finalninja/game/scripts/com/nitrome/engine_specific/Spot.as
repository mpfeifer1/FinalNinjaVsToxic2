package com.nitrome.engine_specific
{
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.Rect;
   import flash.display.BlendMode;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   
   public class Spot extends Encounter
   {
      
      public static const INACTIVE:int = 1;
      
      public static const ACTIVE:int = 2;
      
      public static const WARM_UP_STEP:Number = 0.2;
      
      public var state:int;
      
      private var beam:SpotBeam;
      
      public function Spot(param1:Sprite, param2:Game)
      {
         super(param1,param2,false);
         param1.blendMode = BlendMode.LIGHTEN;
         has_main = true;
         var _loc3_:Sprite = new SpotBeamMC();
         _loc3_.blendMode = BlendMode.LIGHTEN;
         _loc3_.x = (param1 as MovieClip).spot.x;
         _loc3_.y = (param1 as MovieClip).spot.y;
         param2.light_holder.addChild(_loc3_);
         this.beam = new SpotBeam(_loc3_,param2);
         this.state = param2.alert_state;
         if(this.state == ACTIVE)
         {
            param1.alpha = 0;
         }
      }
      
      override public function intersects(param1:Rect) : Boolean
      {
         return param1.intersectsCircle(mc.x + (mc as MovieClip).spot.x,mc.y + (mc as MovieClip).spot.y,30);
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         if(mc.alpha < 1 || param1.state == Player.STEALTH)
         {
            return;
         }
         g.alert();
      }
      
      override public function standdown() : void
      {
         this.state = INACTIVE;
      }
      
      public function main() : void
      {
         if(this.state == INACTIVE && mc.alpha < 1)
         {
            mc.alpha += WARM_UP_STEP;
         }
         else if(this.state == ACTIVE && mc.alpha > 0)
         {
            mc.alpha -= WARM_UP_STEP;
         }
         this.beam.mc.x = mc.x + (mc as MovieClip).spot.x;
         this.beam.mc.y = mc.y + (mc as MovieClip).spot.y;
      }
      
      override public function remove() : void
      {
         if(active)
         {
            active = false;
            g.scroller.map_array_layers[layer][map_y][map_x] = tile_id;
            this.beam.fade = true;
            this.beam.has_main = true;
         }
      }
      
      override public function alert() : void
      {
         this.state = ACTIVE;
      }
   }
}

